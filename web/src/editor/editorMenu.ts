import { pickTolerance } from "../canvas/coordinates";
import { askToConfirm } from "./confirmDialog";
import type { Editor } from "./editor";
import { elements } from "./editorElements";
import { MapMenu } from "./mapMenu";
import { openMenuAt } from "./sessionAnswers";
import type { MenuItemJson } from "./wasmTypes";

export class EditorMenu {
  private readonly menu = new MapMenu(elements.mapMenu);

  constructor(private readonly editor: Editor) {}

  get isOpen(): boolean {
    return this.menu.isOpen;
  }

  contains(target: EventTarget | null): boolean {
    return this.menu.contains(target);
  }

  async open(event: MouseEvent): Promise<void> {
    this.close();
    if (this.editor.state.paper) return;
    const { map } = this.editor.mapAt(event);
    const tolerance = pickTolerance(this.editor.view.canvasView);
    const opened = this.editor.document.edit((session) => openMenuAt(session, map.x, map.y, tolerance));
    this.editor.refresh();
    if (!opened) return;
    this.menu.show(opened, { x: event.clientX, y: event.clientY }, (item) => void this.choose(item));
  }

  private async choose(item: MenuItemJson): Promise<void> {
    this.menu.hide();
    if (item.confirm && !(await askToConfirm(elements.confirmDialog, item.confirm))) {
      this.editor.document.look((session) => session.close_menu());
      this.editor.refresh();
      return;
    }
    this.editor.document.edit((session) => session.choose_menu(item.index));
    this.editor.refresh();
    elements.mapCanvas.focus();
  }

  close(): void {
    if (!this.menu.isOpen) return;
    this.menu.hide();
    this.editor.document.look((session) => session.close_menu());
    this.editor.refresh();
  }
}
