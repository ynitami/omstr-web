import type { CanvasSession } from "../pkg/omstr_wasm.js";
import { editorStateOf } from "./sessionAnswers";
import type { EditorStateJson } from "./wasmTypes";

export class EditorDocument {
  constructor(
    public session: CanvasSession,
    private readonly isWritable: () => boolean,
    private readonly onRevision: (revision: number) => void,
  ) {}

  replace(session: CanvasSession): void {
    const previous = this.session;
    this.session = session;
    previous.free();
  }

  get writable(): boolean {
    return this.isWritable();
  }

  edit<T>(call: (session: CanvasSession) => T): T | undefined {
    if (!this.isWritable()) return undefined;
    const before = this.session.revision();
    const result = call(this.session);
    const after = this.session.revision();
    if (after !== before) this.onRevision(after);
    return result;
  }

  look<T>(call: (session: CanvasSession) => T): T {
    return call(this.session);
  }

  state(): EditorStateJson {
    return editorStateOf(this.session);
  }
}
