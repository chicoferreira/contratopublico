<script
  lang="ts"
  generics="T extends EntityStatistic & { label: string; color: string; href?: string }">
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import SegmentedBar from "$lib/components/SegmentedBar.svelte";
  import type { EntityStatistic } from "$lib/types/api";
  import { formatPercentage } from "$lib/utils";
  import { formatMetric } from "./statistics";
  import { ChevronDown, Info, type LucideIcon } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import { blur, slide } from "svelte/transition";
  import EntityGridCard from "./EntityGridCard.svelte";
  import MetricTabs from "./MetricTabs.svelte";
  import StatTooltip from "./StatTooltip.svelte";

  const {
    title,
    icon: Icon,
    total,
    rows,
    badge,
    more,
  }: {
    title: string;
    icon: LucideIcon;
    total: EntityStatistic;
    rows: T[];
    badge: Snippet<[T]>;
    more: (count: number) => string;
  } = $props();

  const visible = 5;

  let metric = $state<"amount" | "count">("amount");
  let open = $state(false);

  const sorted = $derived(rows.toSorted((a, b) => b[metric] - a[metric]));
  const rowsTotal = $derived(rows.reduce((sum, row) => sum + row[metric], 0));

  const segments = $derived(
    sorted.map((row) => ({ key: row.label, value: row[metric], color: row.color, row })),
  );

  const share = (row: T) => formatPercentage(total[metric] ? row[metric] / total[metric] : 0);
</script>

{#snippet item(row: T)}
  <div class="flex items-center justify-between gap-3">
    <div class="min-w-0">{@render badge(row)}</div>
    <span class="text-sm whitespace-nowrap tabular-nums">
      <span class="font-semibold">{formatMetric(row[metric], metric)}</span>
      <span class="text-muted-foreground">· {share(row)}</span>
    </span>
  </div>
{/snippet}

<EntityGridCard {title} icon={Icon}>
  {#snippet info()}
    {#if rowsTotal > total[metric]}
      <Popover>
        <PopoverTrigger
          class="text-muted-foreground hover:text-foreground cursor-pointer transition-colors"
          aria-label="Mais informação">
          <Info class="size-4" />
        </PopoverTrigger>
        <PopoverContent>
          <p class="text-muted-foreground text-sm">
            A soma passa os 100% porque alguns contratos têm mais do que um tipo.
          </p>
        </PopoverContent>
      </Popover>
    {/if}
  {/snippet}
  {#snippet actions()}
    <MetricTabs bind:value={metric} />
  {/snippet}
  <SegmentedBar {segments}>
    {#snippet tooltip({ row })}
      <StatTooltip
        label={row.label}
        color={row.color}
        statistic={row}
        {metric}
        share={share(row)}
        href={row.href} />
    {/snippet}
  </SegmentedBar>
  <div class="space-y-2">
    {#key metric}
      <div in:blur={{ duration: 300 }}>
        <div class="space-y-2">
          {#each sorted.slice(0, visible) as row (row.label)}
            {@render item(row)}
          {/each}
        </div>
        {#if open}
          <div transition:slide={{ duration: 200 }}>
            <div class="space-y-2 pt-2" transition:blur={{ duration: 200 }}>
              {#each sorted.slice(visible) as row (row.label)}
                {@render item(row)}
              {/each}
            </div>
          </div>
        {/if}
      </div>
    {/key}
    {#if sorted.length > visible}
      <button
        type="button"
        aria-expanded={open}
        onclick={() => (open = !open)}
        class="text-muted-foreground hover:text-foreground mx-auto flex w-fit cursor-pointer items-center gap-0.5 text-xs font-medium transition-colors">
        {open ? "Mostrar menos" : more(sorted.length - visible)}
        <ChevronDown class={["size-3.5 transition-transform", open && "rotate-180"]} />
      </button>
    {/if}
  </div>
</EntityGridCard>
