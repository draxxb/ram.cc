// Run with Node 24 from the source root. No Roblox process or account is required.
import { strict as assert } from "node:assert";
import { moves, recognize } from "../app/src/rogueMoves.ts";

const labels = [
  "Dagger", "Lethality", "Triple Dagger Throw", "Shadowru",
  "Shoulder Throw", "Owl Slash", "Dagger Throw", "Celidus",
  "Agility", "Bane", "Viribus", "Grapple",
];
const expected = [...labels];
expected[3] = "Shadowrush";
expected[7] = "Gelidus";
assert.deepEqual(labels.map(recognize), expected);
assert.equal(moves[recognize("Shadowru")].cd, 8.7);
assert.equal(recognize("Shadowrus h"), "Shadowrush");
for (const raw of ["3nowglob Chair", "Snowglob Chair", "Snowglobe Chair", "3nowglobe chair", "Snowglob e Chair"]) {
  assert.equal(recognize(raw), "Snowglobe Chair");
}
assert.equal(recognize("Custom move"), "Custom move");
assert.equal(recognize(""), "");
for (const name of Object.keys(moves)) assert.equal(recognize(name), name);
console.log("Move names, OCR corrections and unknown-label fallback passed.");
