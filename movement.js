// The watch keeps its own seconds-of-day clock. The page scales each
// frame before handing that time to the scene, so 1x, 0.25x and pause
// never snap the hands back to the wall clock.
"use strict";

function rateOf(speed) {
  if (speed === 0 || speed === 0.25) return speed;
  return 1;
}

function advanceWatchTime(secs, dt, speed) {
  const step = Math.min(0.1, Math.max(0, dt)) * rateOf(speed);
  const next = secs + step;
  const day = 86400;
  const wrapped = next % day;
  return wrapped < 0 ? wrapped + day : wrapped;
}

function speedStatus(speed) {
  const rate = rateOf(speed);
  if (rate === 0) return "speed: paused";
  if (rate === 0.25) return "speed: 0.25x";
  return "speed: 1x";
}

if (typeof module !== "undefined" && module.exports) {
  module.exports = { advanceWatchTime, speedStatus };
}
