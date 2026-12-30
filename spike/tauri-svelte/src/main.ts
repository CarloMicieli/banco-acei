import { mount } from "svelte";
import scenarios from "../../shared/scenarios.json";
import App from "./App.svelte";
import "./app.css";
import { loadFonts, loadImages } from "./lib/assets.ts";
import { board } from "./lib/board.ts";
import { options, setZoom } from "./lib/host.ts";
import { ScenarioState, type Scenario } from "./lib/scenarios.ts";

const opts = await options();
// WebKitGTK also multiplies the pixel ratio by the desktop's text size setting. Undo that: one
// canvas pixel must be one pixel of the window.
if (Math.abs(devicePixelRatio - opts.bufferScale) > 0.001) await setZoom(opts.bufferScale / devicePixelRatio);

const [images] = await Promise.all([opts.renderer === "canvas" ? loadImages() : new Map(), loadFonts()]);
const state = new ScenarioState(board.elements, scenarios.scenarios as unknown as Scenario[]);
state.select(opts.scenario - 1);
mount(App, { target: document.getElementById("app")!, props: { options: opts, state, images } });
