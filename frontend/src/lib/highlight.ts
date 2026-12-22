import type { MatchingRanges } from "$lib/types/api";

export type FieldRanges = MatchingRanges["matchingRanges"];

/** Keeps only the ranges that match the item at `index` of a list field. */
export function itemRanges(ranges: FieldRanges, index: number): FieldRanges {
  return Object.fromEntries(
    Object.entries(ranges).map(([field, matches]) => [
      field,
      matches.filter(({ indices }) => !indices || indices.includes(index)),
    ]),
  );
}
