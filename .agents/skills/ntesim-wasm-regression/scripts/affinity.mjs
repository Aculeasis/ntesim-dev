import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync, readlinkSync } from "node:fs";
import path from "node:path";

export function parseCpuList(value) {
  const cpus = new Set();
  for (const part of value.trim().split(",")) {
    if (!/^\d+(?:-\d+)?$/.test(part)) throw new Error("Invalid CPU list");
    const [first, last = first] = part.split("-").map(Number);
    if (
      !Number.isSafeInteger(first) ||
      !Number.isSafeInteger(last) ||
      last < first ||
      last - first > 1_000_000
    )
      throw new Error("Invalid CPU range");
    for (let cpu = first; cpu <= last; cpu++) cpus.add(cpu);
  }
  return [...cpus].sort((a, b) => a - b);
}

function threadCpus(tid) {
  const status = readFileSync(`/proc/self/task/${tid}/status`, "utf8");
  return parseCpuList(status.match(/^Cpus_allowed_list:\s*(.*)$/m)[1]);
}

export const currentTid = () =>
  path.basename(readlinkSync("/proc/thread-self"));
export const availableCpus = () => threadCpus(currentTid());

export function threadLayout(computeTids) {
  return readdirSync("/proc/self/task").flatMap((tid) => {
    try {
      return [{ tid, cpus: threadCpus(tid), compute: computeTids.has(tid) }];
    } catch (error) {
      if (error.code === "ENOENT" || error.code === "ESRCH") return [];
      throw error;
    }
  });
}

export function validateAllocation(placement, controllerCpu, allowed) {
  if (placement.some((cpu) => !allowed.includes(cpu)))
    throw new Error("Worker CPU is outside inherited affinity");
  if (
    controllerCpu !== null &&
    (!allowed.includes(controllerCpu) || placement.includes(controllerCpu))
  )
    throw new Error("Controller CPU must be a separate inherited CPU");
}

export function pinThread(cpu) {
  if (!availableCpus().includes(cpu))
    throw new Error("Cannot widen inherited thread affinity");
  execFileSync("taskset", ["-pc", String(cpu), currentTid()], {
    stdio: "ignore",
  });
}

// Capture the original allocation before pinning any threads. Helper threads
// may inherit a compute thread's pin, but stay within that original allocation.
export function pinController(cpu, computeTids, allowed) {
  if (!allowed.includes(cpu))
    throw new Error("Controller CPU is outside inherited affinity");
  for (const tid of readdirSync("/proc/self/task")) {
    if (computeTids.has(tid)) continue;
    try {
      const current = threadCpus(tid);
      if (current.length !== 1 || current[0] !== cpu)
        execFileSync("taskset", ["-pc", String(cpu), tid], { stdio: "ignore" });
    } catch (error) {
      // Runtime helper threads can exit while enumerating /proc.
      try {
        threadCpus(tid);
      } catch (gone) {
        if (gone.code === "ENOENT" || gone.code === "ESRCH") continue;
        throw gone;
      }
      throw error;
    }
  }
}
