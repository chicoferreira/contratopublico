<script lang="ts">
  import StatCard from "$lib/components/StatCard.svelte";
  import type { EntityContract, EntityStatistic } from "$lib/types/api";
  import { formatDecimal, formatMoneyRounded, formatNumber, formatPercentage } from "$lib/utils";
  import { BadgeEuro, BuildingComplex, FileText, Trophy } from "@lucide/svelte";

  const {
    total,
    role,
    biggestContract,
    counterpartyCount,
  }: {
    total: EntityStatistic;
    role: "contracting" | "contracted";
    biggestContract: EntityContract;
    counterpartyCount: number;
  } = $props();

  const counterpartyTitle = $derived(
    role === "contracting" ? "Entidades contratadas" : "Entidades contratantes",
  );
  const averageAmount = $derived(total.amount / total.count);
  const averageCount = $derived(total.count / counterpartyCount);
  const biggestAmount = $derived(biggestContract.initialContractualPrice);
  const biggestShare = $derived(biggestAmount / total.amount);
</script>

<div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
  <StatCard
    icon={BadgeEuro}
    title="Valor total"
    value={formatMoneyRounded(total.amount)}
    detail="Soma dos preços contratuais iniciais" />
  <StatCard
    icon={FileText}
    title="Contratos Celebrados"
    value={formatNumber(total.count)}
    detail="Média de {formatMoneyRounded(averageAmount)} por contrato" />
  <StatCard
    icon={BuildingComplex}
    title={counterpartyTitle}
    value={formatNumber(counterpartyCount)}
    detail="Média de {formatDecimal(averageCount)} contratos por entidade" />
  <StatCard
    icon={Trophy}
    title="Maior contrato"
    value={formatMoneyRounded(biggestAmount)}
    detail="{formatPercentage(biggestShare)} do valor total" />
</div>
