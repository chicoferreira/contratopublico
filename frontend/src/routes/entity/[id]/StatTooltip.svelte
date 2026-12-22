<script lang="ts">
  import SearchLink from "$lib/components/SearchLink.svelte";
  import TooltipCard from "$lib/components/TooltipCard.svelte";
  import type { EntityStatistic } from "$lib/types/api";
  import { formatMetric } from "./statistics";

  const {
    label,
    color,
    statistic,
    metric,
    share,
    href,
  }: {
    label: string;
    color?: string;
    statistic: EntityStatistic;
    metric: keyof EntityStatistic;
    share?: string;
    href?: string;
  } = $props();
</script>

{#snippet value(key: keyof EntityStatistic)}
  {#if key === "count" && href}
    <SearchLink {href}>{formatMetric(statistic[key], key)}</SearchLink>
  {:else}
    {formatMetric(statistic[key], key)}
  {/if}
{/snippet}

<TooltipCard {label} {color}>
  <div class="text-sm">
    <span class="text-popover-foreground text-lg font-semibold">{@render value(metric)}</span>
    {share}
  </div>
  <div>{@render value(metric === "amount" ? "count" : "amount")}</div>
</TooltipCard>
