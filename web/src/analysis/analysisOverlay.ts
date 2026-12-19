import type { CanvasView } from "../canvas/coordinates";
import { overlayPoint, type OverlayCommand, type OverlayItem, type OverlayPart, type OverlayRgba } from "../canvas/overlayPainter";
import type { ShapedAnswer } from "./planShapeEditing";
import type { CandidateLegJson, JudgedLegJson, MapPointJson, MistakeJson, PlanShapeJson, ProposedControlJson } from "./trackTypes";

export const TRACK_KIND = "track";

export type PlannedLine = { legKey: string; fromAt: MapPointJson; toAt: MapPointJson; points: MapPointJson[] };

export type ShiftedTrack = { legKey: string; points: MapPointJson[] };

export type AnalysisScene =
  | { kind: "empty" }
  | { kind: "proposal"; controls: ProposedControlJson[]; kept: boolean[] }
  | { kind: "candidates"; leg: CandidateLegJson }
  | { kind: "judged"; legs: JudgedLegJson[]; mistakes: MistakeJson[]; selected: string | null; control: MapPointJson | null }
  | { kind: "offset"; tracks: ShiftedTrack[] }
  | { kind: "passage"; legKeys: string[]; points: MapPointJson[]; controlAt: MapPointJson; passageAt: MapPointJson | null }
  | { kind: "planned"; lines: PlannedLine[]; selected: string | null }
  | { kind: "shape"; fromAt: MapPointJson; toAt: MapPointJson; shaped: ShapedAnswer; selectedBend: number | null };

export type AnalysisOverlay = { items: OverlayItem[]; trackLegs: string[] };

export type MapLabel = { text: string; at: MapPointJson };

export const CANDIDATE_COLORS: OverlayRgba[] = [
  [0.12, 0.42, 0.86, 0.9],
  [0.0, 0.58, 0.33, 0.9],
  [0.86, 0.46, 0.0, 0.9],
];
const TRACK_COLOR: OverlayRgba = [0.85, 0.1, 0.15, 0.9];
const PLAN_COLOR: OverlayRgba = [0.12, 0.42, 0.86, 0.75];
const KEPT_COLOR: OverlayRgba = [0.12, 0.42, 0.86, 0.95];
const DROPPED_COLOR: OverlayRgba = [0.5, 0.5, 0.55, 0.8];
const MISTAKE_COLOR: OverlayRgba = [0.95, 0.5, 0.0, 0.95];
const END_COLOR: OverlayRgba = [0.42, 0.09, 0.66, 0.95];
const SHAPE_COLOR: OverlayRgba = [0.12, 0.42, 0.86, 0.95];
const HANDLE_COLOR: OverlayRgba = [0.35, 0.35, 0.4, 0.9];
const SELECTED_BEND_COLOR: OverlayRgba = [0.95, 0.5, 0.0, 0.95];
const PASSAGE_COLOR: OverlayRgba = [0.0, 0.45, 0.3, 0.95];
const CIRCLE_BEZIER = 0.5523;
const LABEL_COLOR: OverlayRgba = [0.55, 0.05, 0.75, 1];
const LABEL_HALO: OverlayRgba = [1, 1, 1, 0.9];
const LABEL_FONT = 'bold 14px -apple-system, "Hiragino Sans", "Yu Gothic UI", "Segoe UI", system-ui, sans-serif';
const LABEL_OFFSET_PX = 10;
const LABEL_HALO_WIDTH_PX = 3.5;

export function cssColorOf([red, green, blue, alpha]: OverlayRgba): string {
  return `rgba(${Math.round(red * 255)}, ${Math.round(green * 255)}, ${Math.round(blue * 255)}, ${alpha})`;
}

function polyline(kind: string, points: MapPointJson[], color: OverlayRgba, width: number, dash: number[] = []): OverlayItem[] {
  if (points.length < 2) return [];
  const d: OverlayCommand[] = points.map((point, index) => [index === 0 ? "M" : "L", point.x, point.y]);
  return [{ kind, parts: [{ anchor: null, d }], fill: null, stroke: { color, width, dash, round: true }, clipOut: [] }];
}

function ringPart(at: MapPointJson, radius: number): OverlayPart {
  const k = radius * CIRCLE_BEZIER;
  return {
    anchor: [at.x, at.y],
    d: [
      ["M", radius, 0],
      ["C", radius, k, k, radius, 0, radius],
      ["C", -k, radius, -radius, k, -radius, 0],
      ["C", -radius, -k, -k, -radius, 0, -radius],
      ["C", k, -radius, radius, -k, radius, 0],
      ["Z"],
    ],
  };
}

function ring(kind: string, at: MapPointJson, radius: number, color: OverlayRgba, dash: number[] = []): OverlayItem {
  return { kind, parts: [ringPart(at, radius)], fill: null, stroke: { color, width: 2.5, dash, round: true }, clipOut: [] };
}

function dot(kind: string, at: MapPointJson, radius: number, color: OverlayRgba): OverlayItem {
  return { kind, parts: [ringPart(at, radius)], fill: { color, rule: "nonzero" }, stroke: null, clipOut: [] };
}

function legEnds(from: MapPointJson, to: MapPointJson): OverlayItem[] {
  return [ring("analysis-leg-end", from, 11, END_COLOR), ring("analysis-leg-end", to, 11, END_COLOR)];
}

function proposalItems(controls: ProposedControlJson[], kept: boolean[]): OverlayItem[] {
  return controls.map((control, index) =>
    ring("analysis-proposal", control.at, control.maybe ? 6 : 8, kept[index] ? KEPT_COLOR : DROPPED_COLOR, control.maybe || control.how === "missed" ? [3, 3] : []),
  );
}

function candidateItems(leg: CandidateLegJson): OverlayItem[] {
  return [
    ...leg.candidates.flatMap((candidate, index) => polyline("analysis-candidate", candidate.points, CANDIDATE_COLORS[index % CANDIDATE_COLORS.length], 3)),
    ...legEnds(leg.fromAt, leg.toAt),
  ];
}

function shapeCommands(shape: PlanShapeJson): OverlayCommand[] {
  const d: OverlayCommand[] = [["M", shape.start.x, shape.start.y]];
  let from = shape.start;
  for (const segment of shape.segments) {
    const { control1, control2, end } = segment;
    if (control1 === null && control2 === null) d.push(["L", end.x, end.y]);
    else {
      const first = control1 ?? from;
      const second = control2 ?? end;
      d.push(["C", first.x, first.y, second.x, second.y, end.x, end.y]);
    }
    from = end;
  }
  return d;
}

function shapeItems(fromAt: MapPointJson, toAt: MapPointJson, shaped: ShapedAnswer, selectedBend: number | null): OverlayItem[] {
  const line: OverlayItem = { kind: "analysis-shape-line", parts: [{ anchor: null, d: shapeCommands(shaped.shape) }], fill: null, stroke: { color: SHAPE_COLOR, width: 3, dash: [], round: true }, clipOut: [] };
  const handleLines = shaped.handles.flatMap((handle) => polyline("analysis-shape-handle-line", [handle.anchor, handle.position], HANDLE_COLOR, 1.5));
  const handleEnds = shaped.handles.map((handle) => dot("analysis-shape-handle", handle.position, 4, HANDLE_COLOR));
  const bends = shaped.bends.map((bend) =>
    bend.index === selectedBend ? dot("analysis-shape-bend", bend.at, 6, SELECTED_BEND_COLOR) : ring("analysis-shape-bend", bend.at, 5, SHAPE_COLOR, bend.smooth ? [] : [2, 2]),
  );
  return [line, ...handleLines, ...handleEnds, ...bends, ...legEnds(fromAt, toAt)];
}

function offsetItems(tracks: ShiftedTrack[]): AnalysisOverlay {
  const drawn = tracks.filter((track) => track.points.length >= 2);
  return { items: drawn.flatMap((track) => polyline(TRACK_KIND, track.points, TRACK_COLOR, 2.5)), trackLegs: drawn.map((track) => track.legKey) };
}

function passageItems(legKeys: string[], points: MapPointJson[], controlAt: MapPointJson, passageAt: MapPointJson | null): AnalysisOverlay {
  const items = [...polyline(TRACK_KIND, points, TRACK_COLOR, 2.5), ring("analysis-passage-control", controlAt, 11, END_COLOR)];
  if (passageAt) items.push(dot("analysis-passage", passageAt, 5, PASSAGE_COLOR));
  return { items, trackLegs: points.length >= 2 ? legKeys : [] };
}

function judgedItems(legs: JudgedLegJson[], mistakes: MistakeJson[], selected: string | null, control: MapPointJson | null): AnalysisOverlay {
  const shown = legs.filter((leg) => leg.planned && (selected === null || leg.legKey === selected));
  const items = shown.flatMap((leg) => [...polyline("analysis-plan-line", leg.planLine, PLAN_COLOR, 3, [6, 4]), ...polyline(TRACK_KIND, leg.track, TRACK_COLOR, 2.5)]);
  const shownKeys = new Set(shown.map((leg) => leg.legKey));
  items.push(...mistakes.filter((mistake) => shownKeys.has(mistake.legKey)).map((mistake) => dot("analysis-mistake", mistake.at, 5, MISTAKE_COLOR)));
  const selectedLeg = legs.find((leg) => leg.legKey === selected);
  if (selectedLeg) items.push(...legEnds(selectedLeg.fromAt, selectedLeg.toAt));
  if (control) items.push(ring("analysis-selected-control", control, 11, END_COLOR));
  return { items, trackLegs: shown.filter((leg) => leg.track.length >= 2).map((leg) => leg.legKey) };
}

function plannedItems(lines: PlannedLine[], selected: string | null): OverlayItem[] {
  const shown = lines.filter((line) => selected === null || line.legKey === selected);
  const items = shown.flatMap((line) => polyline("analysis-plan-line", line.points, PLAN_COLOR, 3, [6, 4]));
  const selectedLine = lines.find((line) => line.legKey === selected);
  if (selectedLine) items.push(...legEnds(selectedLine.fromAt, selectedLine.toAt));
  return items;
}

export function analysisOverlay(scene: AnalysisScene): AnalysisOverlay {
  switch (scene.kind) {
    case "empty":
      return { items: [], trackLegs: [] };
    case "proposal":
      return { items: proposalItems(scene.controls, scene.kept), trackLegs: [] };
    case "candidates":
      return { items: candidateItems(scene.leg), trackLegs: [] };
    case "judged":
      return judgedItems(scene.legs, scene.mistakes, scene.selected, scene.control);
    case "offset":
      return offsetItems(scene.tracks);
    case "passage":
      return passageItems(scene.legKeys, scene.points, scene.controlAt, scene.passageAt);
    case "planned":
      return { items: plannedItems(scene.lines, scene.selected), trackLegs: [] };
    case "shape":
      return { items: shapeItems(scene.fromAt, scene.toAt, scene.shaped, scene.selectedBend), trackLegs: [] };
  }
}

export function paintLabels(context: CanvasRenderingContext2D, view: CanvasView, devicePixelRatio: number, labels: MapLabel[]): void {
  context.save();
  context.setTransform(devicePixelRatio, 0, 0, devicePixelRatio, 0, 0);
  context.font = LABEL_FONT;
  context.textAlign = "left";
  context.textBaseline = "bottom";
  context.lineJoin = "round";
  context.lineWidth = LABEL_HALO_WIDTH_PX;
  context.strokeStyle = cssColorOf(LABEL_HALO);
  context.fillStyle = cssColorOf(LABEL_COLOR);
  for (const label of labels) {
    const at = overlayPoint(view, label.at, { x: LABEL_OFFSET_PX, y: LABEL_OFFSET_PX });
    context.strokeText(label.text, at.x, at.y);
    context.fillText(label.text, at.x, at.y);
  }
  context.restore();
}
