// Axis labels of the dashboard chart must be unique: a keyed {#each} throws on
// duplicates, and the dashboard then stays on "loading" (found in rc.2 with one case).
import assert from "node:assert/strict";
import { axisTicks } from "../src/lib/phases.ts";

assert.deepEqual(axisTicks(1), [0, 1]);
assert.deepEqual(axisTicks(2), [0, 1, 2]);
assert.deepEqual(axisTicks(20), [0, 10, 20]);
for (let y = 1; y <= 200; y++) {
  const ticks = axisTicks(y);
  assert.equal(new Set(ticks).size, ticks.length, `duplicate axis label for ${y}`);
}
console.log("Chart axis labels: ok");
