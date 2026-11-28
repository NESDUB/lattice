import type { BoundingBox } from "../schema/geometry";
import { area } from "../core/rect";

export function measureArea(box: BoundingBox): number {
  return area(box);
}
