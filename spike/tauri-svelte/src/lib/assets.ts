// SVG assets and fonts. The markup is bundled as text; each file is parsed once, at start.
import bold from "../../../shared/fonts/FiraSansCondensed-Bold.otf?url";
import medium from "../../../shared/fonts/FiraSansCondensed-Medium.otf?url";

const files = import.meta.glob<string>("../../../shared/assets/*.svg", { eager: true, query: "?raw", import: "default" });

/** Asset name (file name without extension) to SVG markup. */
export const markup = new Map(
  Object.entries(files).map(([path, svg]) => [path.slice(path.lastIndexOf("/") + 1, -4), svg]),
);

/**
 * Track lamp groups stand edge to edge, and two antialiased edges in the same place let a trace of
 * the background through. The black strip in the original drawing goes on beyond the crop, so the
 * image of a lamp group shows this much more of it on the right (in SVG units). The renderer uses
 * the extra piece only under a following group.
 */
export const TRACK_OVERLAP = 1;
export const isTrack = (asset: string) => asset.startsWith("cdb-");

function withOverlap(svg: string): string {
  return svg.replace(/width="(\d+)"( height="\d+" viewBox="\d+ \d+ )\d+/, (_, width: string, middle: string) => {
    const wider = Number(width) + TRACK_OVERLAP;
    return `width="${wider}"${middle}${wider}`;
  });
}

/** One vector image per asset, for drawing on a canvas at any scale. */
export async function loadImages(): Promise<Map<string, HTMLImageElement>> {
  const load = async ([name, svg]: [string, string]): Promise<[string, HTMLImageElement]> => {
    const url = URL.createObjectURL(new Blob([isTrack(name) ? withOverlap(svg) : svg], { type: "image/svg+xml" }));
    const image = new Image();
    image.src = url;
    await image.decode();
    URL.revokeObjectURL(url);
    return [name, image];
  };
  return new Map(await Promise.all([...markup].map(load)));
}

/** The same markup as one `<symbol>` per asset, for `<use>`. */
export function symbols(): string {
  const parser = new DOMParser();
  let out = "";
  for (const [name, svg] of markup) {
    const root = parser.parseFromString(svg, "image/svg+xml").documentElement;
    out += `<symbol id="${name}" viewBox="${root.getAttribute("viewBox")}">${root.innerHTML}</symbol>`;
  }
  return out;
}

export const FONT = "Board";

export async function loadFonts(): Promise<void> {
  const faces = [new FontFace(FONT, `url(${bold})`, { weight: "700" }), new FontFace(FONT, `url(${medium})`, { weight: "500" })];
  for (const face of faces) document.fonts.add(await face.load());
}
