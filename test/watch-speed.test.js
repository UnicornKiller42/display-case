const test = require("node:test");
const assert = require("node:assert/strict");
const { advanceWatchTime, speedStatus } = require("../movement.js");

test("1x advances the movement by the frame", () => {
  const next = advanceWatchTime(1000, 0.016, 1);
  assert.ok(Math.abs(next - 1000.016) < 1e-9);
});

test("0.25x advances at quarter speed", () => {
  const next = advanceWatchTime(1000, 0.016, 0.25);
  assert.ok(Math.abs(next - 1000.004) < 1e-9);
});

test("quarter speed over one real second is a quarter second", () => {
  let t = 500;
  for (let i = 0; i < 50; i++) t = advanceWatchTime(t, 0.02, 0.25);
  assert.ok(Math.abs(t - 500.25) < 1e-9);
});

test("pause holds the movement where it is", () => {
  assert.equal(advanceWatchTime(1000.25, 0.5, 0), 1000.25);
});

test("leaving pause continues from the frozen time", () => {
  const frozen = advanceWatchTime(4321.5, 2, 0);
  const resumed = advanceWatchTime(frozen, 0.016, 1);
  assert.ok(Math.abs(resumed - 4321.516) < 1e-9);
  const slow = advanceWatchTime(frozen, 0.016, 0.25);
  assert.ok(Math.abs(slow - 4321.504) < 1e-9);
});

test("a long frame does not skip the gears", () => {
  assert.ok(Math.abs(advanceWatchTime(10, 5, 1) - 10.1) < 1e-9);
  assert.ok(Math.abs(advanceWatchTime(10, 5, 0.25) - 10.025) < 1e-9);
  assert.equal(advanceWatchTime(10, 5, 0), 10);
});

test("time stays inside one day", () => {
  const next = advanceWatchTime(86399.95, 0.1, 1);
  assert.ok(next >= 0 && next < 86400);
  assert.ok(Math.abs(next - 0.05) < 1e-6);
});

test("speed status names the current rate", () => {
  assert.equal(speedStatus(1), "speed: 1x");
  assert.equal(speedStatus(0.25), "speed: 0.25x");
  assert.equal(speedStatus(0), "speed: paused");
});
