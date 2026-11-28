import type { BoundingBox } from "../schema/geometry";

export function area(box: BoundingBox): number {
  return box.width * box.height;
}
