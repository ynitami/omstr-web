export const PROJECT_FILE_PROBLEM_KINDS = [
  "project.unreadableJson",
  "project.notAProject",
  "project.missingVersion",
  "project.newerVersion",
  "project.missingMigration",
  "project.unconvertibleDescription",
  "project.undecodableEvent",
  "project.unknownFork",
  "project.forkContainsItself",
  "project.forkStillReferenced",
  "project.forksNestedTooDeeply",
  "archive.notAZip",
  "archive.truncated",
  "archive.corrupt",
  "archive.unsupported",
  "archive.unsafeName",
  "archive.duplicateName",
  "archive.crcMismatch",
  "archive.tooLarge",
  "archive.missingManifest",
  "archive.unreadableManifest",
  "archive.newerArchiveVersion",
  "archive.missingEntry",
  "archive.invalidArchiveVersion",
  "archive.repeatedEntry",
  "archive.tooLargeInTotal",
  "archive.unknownUnderlay",
  "encode.nonFiniteNumber",
  "archiveWrite.unknownUnderlay",
  "archiveWrite.unsafeUnderlayID",
  "archiveWrite.tooLarge",
] as const;

export type ProjectFileProblemKind = (typeof PROJECT_FILE_PROBLEM_KINDS)[number];

export type ProjectFileProblem = {
  kind: ProjectFileProblemKind;
  detail: string;
  found: number | null;
  supported: number | null;
};

type WasmProjectFileError = {
  kind(): string;
  detail(): string;
  found(): number | undefined;
  supported(): number | undefined;
};

function isWasmProjectFileError(value: unknown): value is WasmProjectFileError {
  return typeof value === "object" && value !== null && "kind" in value && "detail" in value && typeof value.kind === "function";
}

function isKnownKind(kind: string): kind is ProjectFileProblemKind {
  return (PROJECT_FILE_PROBLEM_KINDS as readonly string[]).includes(kind);
}

export function projectFileProblemOf(error: unknown): ProjectFileProblem | null {
  if (!isWasmProjectFileError(error)) return null;
  const kind = error.kind();
  if (!isKnownKind(kind)) return null;
  return { kind, detail: error.detail(), found: error.found() ?? null, supported: error.supported() ?? null };
}

export type ProjectFileOutcome<T> = { ok: true; value: T } | { ok: false; problem: ProjectFileProblem };
