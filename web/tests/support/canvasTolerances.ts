import { BLOCK_THRESHOLD, EDGE_FREE_THRESHOLD, type Judgement } from "./pixelJudge.ts";

export const TAG_WIDTH_SHARE_LIMIT = 0.15;
export const CUSTOM_TEXT_GROW_PIXELS = 3;
export const PIXEL_THRESHOLD_AGAINST_SWIFT_TILES_SHRUNK_FROM_4_TO_3_PIXELS_PER_MM = 0.035;

export function failsAgainstSwiftShrunkTiles(judgement: Judgement) {
  return (
    judgement.rate > PIXEL_THRESHOLD_AGAINST_SWIFT_TILES_SHRUNK_FROM_4_TO_3_PIXELS_PER_MM ||
    judgement.edgeFreeRate > EDGE_FREE_THRESHOLD ||
    judgement.blockRate > BLOCK_THRESHOLD
  );
}
