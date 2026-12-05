export type UnderlaySummary = {
  id: string;
  kind: string;
  relativePath: string;
  contentHash: string | null;
};

export type ProjectSummary = {
  eventName: string;
  courseCount: number;
  underlays: UnderlaySummary[];
};

export function parseProjectSummary(json: string): ProjectSummary {
  return JSON.parse(json) as ProjectSummary;
}
