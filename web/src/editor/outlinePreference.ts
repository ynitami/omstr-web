const OUTLINE_HIDDEN_KEY = "omstr-editor-outline-hidden";

export function outlineShown(): boolean {
  try {
    return localStorage.getItem(OUTLINE_HIDDEN_KEY) !== "true";
  } catch {
    return true;
  }
}

export function rememberOutlineShown(shown: boolean): void {
  try {
    localStorage.setItem(OUTLINE_HIDDEN_KEY, String(!shown));
  } catch {
    return;
  }
}
