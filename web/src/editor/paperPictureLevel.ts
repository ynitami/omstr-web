export const PAPER_PICTURE_LEVELS = [4, 8, 16] as const;
export const PAPER_PICTURE_MAXIMUM_PIXELS = 24_000_000;

export function paperPictureLevel(pixelsPerMillimetre: number, paper: { width: number; height: number }): number {
  const fitting = PAPER_PICTURE_LEVELS.filter((level) => paper.width * paper.height * level * level <= PAPER_PICTURE_MAXIMUM_PIXELS);
  return fitting.find((level) => level >= pixelsPerMillimetre) ?? fitting.at(-1) ?? PAPER_PICTURE_LEVELS[0];
}
