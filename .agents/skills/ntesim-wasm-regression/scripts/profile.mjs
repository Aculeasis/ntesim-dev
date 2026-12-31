import { parseArgs } from "node:util";
import { NOISE_PERCENT, comparisonProtocol } from "./comparison.mjs";

export function measurementProfile(args, defaultWorkers) {
  const { values, positionals } = parseArgs({
    args,
    allowPositionals: true,
    options: {
      workers: { type: "string" },
      "noise-percent": { type: "string" },
      "controller-cpu": { type: "string" },
      "warmup-pairs": { type: "string" },
      "balanced-pairs": { type: "string" },
    },
  });
  const [output, ...cpus] = positionals;
  if (!output)
    throw new Error("Expected an output directory and CPU placement");
  const workers = Number(values.workers ?? defaultWorkers);
  const noisePercent = Number(values["noise-percent"] ?? NOISE_PERCENT);
  const controllerCpu =
    values["controller-cpu"] === undefined
      ? null
      : Number(values["controller-cpu"]);
  const warmupPairs = Number(values["warmup-pairs"] ?? 1);
  const balancedPairs =
    values["balanced-pairs"] === undefined
      ? null
      : Number(values["balanced-pairs"]);
  comparisonProtocol(warmupPairs, balancedPairs);
  if (
    controllerCpu !== null &&
    (!/^\d+$/.test(values["controller-cpu"]) ||
      !Number.isSafeInteger(controllerCpu))
  )
    throw new Error("Controller CPU must be a nonnegative integer");
  if (!Number.isInteger(workers) || workers < 1)
    throw new Error("Worker count must be a positive integer");
  if (
    values["noise-percent"]?.trim() === "" ||
    !Number.isFinite(noisePercent) ||
    noisePercent < 0
  )
    throw new Error("Noise threshold must be a finite nonnegative percentage");
  if (
    cpus.some((cpu) => !/^\d+$/.test(cpu) || !Number.isSafeInteger(Number(cpu)))
  )
    throw new Error("CPU placement must contain nonnegative integer IDs");
  const placement = cpus.slice(0, workers).map(Number);
  if (new Set(placement).size !== workers)
    throw new Error("Insufficient distinct CPUs");
  return {
    output,
    workers,
    noisePercent,
    placement,
    controllerCpu,
    warmupPairs,
    balancedPairs,
  };
}
