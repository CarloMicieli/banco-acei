import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { ScenarioState } from "../src/lib/scenarios.ts";

const read = (name: string) => JSON.parse(readFileSync(new URL(`../../shared/${name}`, import.meta.url), "utf8"));
const { elements } = read("board.json");
const { scenarios } = read("scenarios.json");

test("a switch reports exactly the elements that differ", () => {
  const state = new ScenarioState(elements, scenarios);
  for (const next of [1, 2, 0, 2, 1, 0]) {
    const before = { ...state.assets };
    const changed = state.select(next);
    for (const { id, asset } of elements) {
      assert.equal(state.assets[id], scenarios[next].states[id] ?? asset);
      assert.equal(changed.includes(id), before[id] !== state.assets[id], id);
    }
    assert.deepEqual(state.select(next), []);
  }
});
