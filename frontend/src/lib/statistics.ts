import { fetchStatistics } from "$lib";
import type { Statistics } from "$lib/types/api";

const EMPTY_STATISTICS: Statistics = {
  totalSpentLast365Days: 0,
  contractsLast365Days: 0,
  totalSpentLast30Days: 0,
  contractsLast30Days: 0,
  totalSpentLast7Days: 0,
  contractsLast7Days: 0,
};

const STATISTICS_TTL_MS = 5 * 60 * 1000;

let cachedStatistics: Statistics | null = null;
let cachedAt = 0;

export async function getCachedStatistics(fetchFn = fetch): Promise<Statistics> {
  const now = Date.now();
  if (cachedStatistics && now - cachedAt < STATISTICS_TTL_MS) {
    return cachedStatistics;
  }

  const result = await fetchStatistics(fetchFn);

  if (result.ok) {
    cachedStatistics = result.data;
    cachedAt = now;
    return result.data;
  }

  console.error(result.message);
  return cachedStatistics ?? EMPTY_STATISTICS;
}
