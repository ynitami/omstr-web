export type StorageProblemKind =
  | "deviceStorageUnavailable"
  | "quotaExceeded"
  | "permissionDenied"
  | "openInAnotherTab"
  | "newerLayout"
  | "layoutChangedByNewerTab"
  | "waitingForOtherTabs"
  | "projectMissing"
  | "runMissing"
  | "writeFailed"
  | "saveFileChangedElsewhere"
  | "saveFilePermissionDenied"
  | "saveFileUnavailable";

export class StorageProblem extends Error {
  readonly kind: StorageProblemKind;

  constructor(kind: StorageProblemKind, detail = "") {
    super(detail ? `${kind}: ${detail}` : kind);
    this.name = "StorageProblem";
    this.kind = kind;
  }
}

const describe = (error: unknown) => (error instanceof Error ? `${error.name}: ${error.message}` : String(error));

export function storageProblemOf(error: unknown): StorageProblem {
  if (error instanceof StorageProblem) return error;
  if (error instanceof DOMException) {
    if (error.name === "QuotaExceededError") return new StorageProblem("quotaExceeded", describe(error));
    if (error.name === "NotAllowedError" || error.name === "SecurityError") return new StorageProblem("permissionDenied", describe(error));
    if (error.name === "NotFoundError") return new StorageProblem("projectMissing", describe(error));
  }
  return new StorageProblem("writeFailed", describe(error));
}
