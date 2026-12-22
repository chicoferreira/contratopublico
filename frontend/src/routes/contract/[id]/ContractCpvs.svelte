<script lang="ts">
  import ContractCpvBadge from "$lib/components/ContractCpvBadge.svelte";
  import InfoBadge from "$lib/components/InfoBadge.svelte";
  import SegmentedBar from "$lib/components/SegmentedBar.svelte";
  import TooltipCard from "$lib/components/TooltipCard.svelte";
  import type { ContractCpv } from "$lib/types/api";
  import { formatMoney, formatPercentage } from "$lib/utils";
  import { Tag } from "@lucide/svelte";
  import GridCardTitle from "./GridCardTitle.svelte";

  const { cpvs }: { cpvs: ContractCpv[] } = $props();

  const COLORS = [
    "text-blue-500",
    "text-orange-500",
    "text-emerald-500",
    "text-purple-500",
    "text-pink-500",
    "text-cyan-500",
    "text-amber-500",
    "text-indigo-500",
  ];

  const hasValues = $derived(cpvs.some((cpv) => cpv.value !== null));

  const segments = $derived(
    cpvs
      .map((cpv, key) => ({
        key,
        cpv,
        value: cpv.value ?? 0,
        color: `bg-current ${COLORS[key % COLORS.length]}`,
      }))
      .filter(({ value }) => value > 0),
  );
  const hasBar = $derived(segments.length > 1);
  const segmentsTotal = $derived(segments.reduce((sum, { value }) => sum + value, 0));
</script>

<GridCardTitle title={cpvs.length > 1 ? `CPVs (${cpvs.length})` : "CPV"} icon={Tag}>
  {#if hasBar}
    <SegmentedBar {segments}>
      {#snippet tooltip({ cpv, value, color })}
        <TooltipCard label={cpv.designation} {color}>
          <div class="text-popover-foreground text-lg font-semibold">{formatMoney(value)}</div>
          <div>{formatPercentage(value / segmentsTotal)} do valor dos CPVs</div>
        </TooltipCard>
      {/snippet}
    </SegmentedBar>
  {/if}
  {#each cpvs as cpv, index (index)}
    {@const color = hasBar && (cpv.value ?? 0) > 0 ? COLORS[index % COLORS.length] : undefined}
    <div class="flex items-center justify-between gap-3">
      <div class="flex min-w-0 items-center gap-1.5">
        <div class="flex min-w-0">
          <ContractCpvBadge {cpv} iconClass={color} designationClass="max-w-none" />
        </div>
        {#if cpv.main}
          <InfoBadge title="Principal" variant="outline" class="shrink-0">
            <p>CPV que a entidade indicou como o principal do contrato.</p>
          </InfoBadge>
        {/if}
      </div>
      {#if hasValues}
        <span class="text-sm font-semibold whitespace-nowrap tabular-nums">
          {#if cpv.value !== null}
            {formatMoney(cpv.value)}
          {:else}
            <span class="text-muted-foreground" title="Valor não indicado">—</span>
          {/if}
        </span>
      {/if}
    </div>
  {:else}
    <p class="text-muted-foreground text-sm">Sem códigos CPV associados</p>
  {/each}
</GridCardTitle>
