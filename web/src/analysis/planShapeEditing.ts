import type { MapPoint } from "../canvas/coordinates";
import { AnswerProblem, drawPlanShape, editPlanShape, hitPlanShape } from "./trackAnswers";
import type { MapPointJson, PlanShapeAnswerJson, PlanShapeEditJson, PlanShapeHitJson, PlanShapeJson, PlanStartJson } from "./trackTypes";

export type ShapedAnswer = Extract<PlanShapeAnswerJson, { kind: "shaped" }>;
export type ShapeEditMode = "edit" | "draw";
export type EditedLeg = { legKey: string; from: string; to: string; fromAt: MapPointJson; toAt: MapPointJson };

export function shapedOf(answer: PlanShapeAnswerJson): ShapedAnswer {
  if (answer.kind === "problem") throw new AnswerProblem(answer.problem);
  return answer;
}

export class ShapeEditing {
  changed = false;
  selectedBend: number | null = null;
  private placed: MapPointJson[] = [];

  private constructor(
    readonly leg: EditedLeg,
    readonly start: PlanStartJson,
    public mode: ShapeEditMode,
    public shaped: ShapedAnswer,
  ) {}

  static editing(leg: EditedLeg, start: PlanStartJson, answer: PlanShapeAnswerJson): ShapeEditing {
    return new ShapeEditing(leg, start, "edit", shapedOf(answer));
  }

  static drawing(leg: EditedLeg): ShapeEditing {
    const editing = new ShapeEditing(leg, { kind: "drawn" }, "draw", shapedOf(drawPlanShape({ fromAt: leg.fromAt, toAt: leg.toAt, placed: [] })));
    editing.changed = true;
    return editing;
  }

  get placedCount(): number {
    return this.placed.length;
  }

  get shape(): PlanShapeJson {
    return this.shaped.shape;
  }

  get selectedSmooth(): boolean | null {
    if (this.selectedBend === null) return null;
    return this.shaped.bends.find((bend) => bend.index === this.selectedBend)?.smooth ?? null;
  }

  hit(at: MapPoint, toleranceMm: number): PlanShapeHitJson {
    return hitPlanShape({ shape: this.shape, at, toleranceMm });
  }

  edit(edit: PlanShapeEditJson, from: PlanShapeJson = this.shape): boolean {
    const answer = editPlanShape({ shape: from, edit });
    if (answer.kind === "problem") return false;
    this.shaped = answer;
    this.changed = true;
    this.mode = "edit";
    this.placed = [];
    if (this.selectedBend !== null && this.selectedBend >= answer.bends.length) this.selectedBend = null;
    return true;
  }

  select(index: number | null): void {
    this.selectedBend = index;
  }

  place(at: MapPoint): void {
    if (this.mode !== "draw") return;
    this.redraw([...this.placed, { x: at.x, y: at.y }]);
  }

  movePlaced(index: number, to: MapPoint): void {
    if (this.mode !== "draw" || index >= this.placed.length) return;
    this.redraw(this.placed.map((at, placedAt) => (placedAt === index ? { x: to.x, y: to.y } : at)));
    this.selectedBend = index;
  }

  undo(): void {
    if (this.mode !== "draw" || this.placed.length === 0) return;
    this.redraw(this.placed.slice(0, -1));
  }

  removeSelected(): boolean {
    const index = this.selectedBend;
    if (index === null) return false;
    if (this.mode === "draw") {
      this.redraw(this.placed.filter((_, at) => at !== index));
      return true;
    }
    const removed = this.edit({ kind: "removeBend", index });
    if (removed) this.selectedBend = null;
    return removed;
  }

  toggleSelected(): boolean {
    const index = this.selectedBend;
    if (index === null) return false;
    return this.edit({ kind: "toggleSmooth", index });
  }

  private redraw(placed: MapPointJson[]): void {
    this.shaped = shapedOf(drawPlanShape({ fromAt: this.leg.fromAt, toAt: this.leg.toAt, placed }));
    this.placed = placed;
    this.selectedBend = null;
  }
}
