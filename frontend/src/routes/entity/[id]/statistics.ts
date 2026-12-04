import type { EntityStatistic } from "$lib/types/api";
import { formatContracts, formatMoneyRounded } from "$lib/utils";

export function formatMetric(value: number, metric: keyof EntityStatistic) {
  return metric === "amount" ? formatMoneyRounded(value) : formatContracts(value);
}

export function sumStatistics(rows: EntityStatistic[]): EntityStatistic {
  return rows.reduce(
    (total, row) => ({ count: total.count + row.count, amount: total.amount + row.amount }),
    { count: 0, amount: 0 },
  );
}
