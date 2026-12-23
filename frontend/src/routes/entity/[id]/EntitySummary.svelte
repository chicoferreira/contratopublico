<script lang="ts">
  import StatCard from "$lib/components/StatCard.svelte";
  import type {
    EntityContract,
    EntityCounterpartyTotal,
    EntityRole,
    EntityStatistic,
  } from "$lib/types/api";
  import { formatDecimal, formatMoneyRounded, formatNumber, formatPercentage } from "$lib/utils";
  import { BadgeEuro, BuildingComplex, FileText, Trophy } from "@lucide/svelte";

  const {
    total,
    role,
    amountRank,
    biggestContract,
    counterpartyTotal,
  }: {
    total: EntityStatistic;
    role: EntityRole;
    amountRank: number | null;
    biggestContract: EntityContract;
    counterpartyTotal: EntityCounterpartyTotal;
  } = $props();

  const counterpartyTitle = $derived(
    role === "contracting" ? "Entidades contratadas" : "Entidades contratantes",
  );
  const averageAmount = $derived(total.amount / total.count);
  const average = $derived(counterpartyTotal.count / counterpartyTotal.entities);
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
    value={formatNumber(counterpartyTotal.entities)}
    detail={average
      ? `Média de ${formatDecimal(average)} ${formatDecimal(average) === "1" ? "contrato" : "contratos"} por entidade`
      : undefined} />
  {#if amountRank}
    <StatCard
      icon={Trophy}
      title="Ranking por valor total"
      value="{formatNumber(amountRank)}.ª posição"
      detail="Entre as entidades {role === 'contracting' ? 'contratantes' : 'contratadas'}" />
  {:else}
    <StatCard
      icon={Trophy}
      title="Maior contrato"
      value={formatMoneyRounded(biggestAmount)}
      detail={total.amount ? `${formatPercentage(biggestShare)} do valor total` : undefined} />
  {/if}
</div>
