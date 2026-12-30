// Scenario states and the difference between two of them.
export type States = Record<string, string>;
export interface Scenario { key: string; name: string; states: States }
interface Element { id: string; asset: string }

export class ScenarioState {
  /** Current asset of every element. */
  readonly assets: States = {};
  current = 0;
  readonly scenarios: readonly Scenario[];
  private readonly elements: readonly Element[];

  constructor(elements: readonly Element[], scenarios: readonly Scenario[]) {
    this.elements = elements;
    this.scenarios = scenarios;
    for (const e of elements) this.assets[e.id] = scenarios[0]!.states[e.id] ?? e.asset;
  }

  /** Switch to scenario `index` and return the ids of the elements that changed, and only those. */
  select(index: number): string[] {
    const { states } = this.scenarios[index]!;
    const changed: string[] = [];
    for (const { id, asset } of this.elements) {
      const next = states[id] ?? asset;
      if (this.assets[id] !== next) {
        this.assets[id] = next;
        changed.push(id);
      }
    }
    this.current = index;
    return changed;
  }
}
