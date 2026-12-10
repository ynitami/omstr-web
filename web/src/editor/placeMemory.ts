export type Place = { stage: number; course: string | null };

const KEY_PREFIX = "omstr-editor-place:";

function keyOf(projectId: string): string {
  return `${KEY_PREFIX}${projectId}`;
}

export function rememberedPlace(projectId: string): Place | null {
  const text = localStorage.getItem(keyOf(projectId));
  if (text === null) return null;
  try {
    const place = JSON.parse(text) as Partial<Place>;
    return typeof place.stage === "number" ? { stage: place.stage, course: typeof place.course === "string" ? place.course : null } : null;
  } catch {
    return null;
  }
}

export function rememberPlace(projectId: string, place: Place): void {
  localStorage.setItem(keyOf(projectId), JSON.stringify(place));
}
