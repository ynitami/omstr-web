const EDITOR_PAGE = "/editor.html";
const ANALYSIS_PAGE = "/analysis.html";
const PROJECTS_PAGE = "/projects.html";
const PROJECT_PARAMETER = "project";
const PROJECT_ID_SHAPE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

export type ProjectIdReading = { kind: "found"; id: string } | { kind: "missing" } | { kind: "malformed" };

export function editorUrl(projectId: string): string {
  return `${EDITOR_PAGE}?${new URLSearchParams({ [PROJECT_PARAMETER]: projectId })}`;
}

export function analysisUrl(projectId: string): string {
  return `${ANALYSIS_PAGE}?${new URLSearchParams({ [PROJECT_PARAMETER]: projectId })}`;
}

export function projectsUrl(): string {
  return PROJECTS_PAGE;
}

export function readProjectId(location: { search: string }): ProjectIdReading {
  const text = new URLSearchParams(location.search).get(PROJECT_PARAMETER);
  if (text === null || text === "") return { kind: "missing" };
  return PROJECT_ID_SHAPE.test(text) ? { kind: "found", id: text } : { kind: "malformed" };
}

export function projectIdFromLocation(location: { search: string }): string | null {
  const reading = readProjectId(location);
  return reading.kind === "found" ? reading.id : null;
}
