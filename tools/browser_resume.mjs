// Exercise the Worker's rejection of a stale compiled artifact.
export async function resumeInBrowser(page, serverUrl, artifacts, retained) {
  const workerFile = Object.keys(artifacts).find((file) =>
    /\/worker-.*\.js$/.test(file),
  );
  const wasmFile = Object.keys(artifacts).find(
    (file) => file.includes("ntesim_wasm_bg") && file.endsWith(".wasm"),
  );
  return page.evaluate(
    async ({ workerUrl, wasmUrl, retained }) => {
      const worker = new Worker(workerUrl, { type: "module" });
      try {
        return await new Promise((resolve, reject) => {
          const timer = setTimeout(
            () => reject(Error("Resume Worker timeout")),
            30000,
          );
          worker.onerror = (event) => {
            clearTimeout(timer);
            reject(Error(event.message));
          };
          worker.onmessage = ({ data }) => {
            if (data.type === "SUCCESS" || data.type === "ERROR") {
              clearTimeout(timer);
              resolve(data);
            }
          };
          worker.postMessage({
            id: 1,
            type: "SIMULATE_NTE",
            wasmSource: wasmUrl,
            payload: { source: retained.source, resume: retained },
          });
        });
      } finally {
        worker.terminate();
      }
    },
    {
      workerUrl: new URL(workerFile.replace("target/web/", ""), serverUrl).href,
      wasmUrl: new URL(wasmFile.replace("target/web/", ""), serverUrl).href,
      retained,
    },
  );
}
