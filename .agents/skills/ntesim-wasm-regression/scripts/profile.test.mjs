import assert from "node:assert/strict";
import test from "node:test";
import { measurementProfile } from "./profile.mjs";
import { NOISE_PERCENT } from "./comparison.mjs";

test("default profile preserves automatic Workers and the existing threshold", () => {
  assert.deepEqual(measurementProfile(["output", "0", "2", "4"], 2), {
    output: "output",
    workers: 2,
    noisePercent: NOISE_PERCENT,
    placement: [0, 2],
    controllerCpu: null,
    warmupPairs: 1,
    balancedPairs: null,
  });
});

test("explicit profile uses three Workers without changing hardware concurrency", () => {
  assert.deepEqual(
    measurementProfile(
      ["--workers", "3", "--noise-percent", "2", "output", "0", "1", "2"],
      2,
    ),
    {
      output: "output",
      workers: 3,
      noisePercent: 2,
      placement: [0, 1, 2],
      controllerCpu: null,
      warmupPairs: 1,
      balancedPairs: null,
    },
  );
  assert.equal(
    measurementProfile(["--noise-percent", "0", "output", "0"], 1).noisePercent,
    0,
  );
});

test("dedicated placement and balanced repetitions are explicit profile inputs", () => {
  assert.deepEqual(
    measurementProfile(
      [
        "output",
        "1",
        "2",
        "3",
        "--workers",
        "3",
        "--controller-cpu",
        "0",
        "--warmup-pairs",
        "3",
        "--balanced-pairs",
        "4",
      ],
      2,
    ),
    {
      output: "output",
      workers: 3,
      noisePercent: NOISE_PERCENT,
      placement: [1, 2, 3],
      controllerCpu: 0,
      warmupPairs: 3,
      balancedPairs: 4,
    },
  );
});

test("invalid counts, thresholds, arguments and CPU placement fail", () => {
  for (const value of ["0", "-1", "1.5", "NaN", "Infinity", ""]) {
    assert.throws(
      () => measurementProfile([`--workers=${value}`, "output", "0"], 1),
      /Worker count/,
    );
  }
  for (const value of ["-1", "NaN", "Infinity", "", " "]) {
    assert.throws(
      () => measurementProfile([`--noise-percent=${value}`, "output", "0"], 1),
      /Noise threshold/,
    );
  }
  for (const cpus of [["0"], ["0", "0"], ["0", "-1"], ["0", "1.5"]])
    assert.throws(() => measurementProfile(["output", ...cpus], 2));
  assert.throws(() => measurementProfile([], 1), /output directory/);
  assert.throws(() => measurementProfile(["--unknown", "output"], 1));
  for (const option of ["--warmup-pairs", "--balanced-pairs"])
    for (const value of ["0", "-1", "1.5", "NaN", "Infinity", "", " "])
      assert.throws(() =>
        measurementProfile([option, value, "output", "0"], 1),
      );
  for (const value of ["-1", "1.5", "NaN", "", " ", "9007199254740992"])
    assert.throws(
      () => measurementProfile([`--controller-cpu=${value}`, "output", "0"], 1),
      /Controller CPU/,
    );
});
