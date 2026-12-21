<script
  lang="ts"
  generics="T extends EntityStatistic & { label: string; color: string; href?: string }">
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import type { EntityStatistic } from "$lib/types/api";
  import { formatPercentage } from "$lib/utils";
  import { formatMetric } from "./statistics";
  import { ChevronDown, Info, type LucideIcon } from "@lucide/svelte";
  import { Tooltip } from "bits-ui";
  import type { Snippet } from "svelte";
  import { blur, slide } from "svelte/transition";
  import EntityGridCard from "./EntityGridCard.svelte";
  import MetricTabs from "./MetricTabs.svelte";
  import StatTooltip from "./StatTooltip.svelte";
  import { TOOLTIP_CLOSE_DELAY, tooltipOwner } from "./tooltips.svelte";

  const id = $props.id();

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

  // bits-ui has no option to delay closing the tooltip, so its open state is controlled here.
  let shown = $state<string>();
  let timer: ReturnType<typeof setTimeout>;
  const active = $derived(tooltipOwner.id === id ? shown : undefined);

  function show(label: string) {
    clearTimeout(timer);
    shown = label;
    tooltipOwner.id = id;
  }

  // On touch, a tap opens the tooltip and a tap outside closes it.
  function enter(event: PointerEvent, label: string) {
    if (event.pointerType !== "touch") show(label);
  }

  function leave(event: PointerEvent) {
    if (event.pointerType === "touch") return;
    timer = setTimeout(() => (shown = undefined), TOOLTIP_CLOSE_DELAY);
  }

  // A tap on another segment opens its tooltip before this one is told to close.
  function dismiss(label: string) {
    if (shown === label) shown = undefined;
  }

  const sorted = $derived(rows.toSorted((a, b) => b[metric] - a[metric]));
  const rowsTotal = $derived(rows.reduce((sum, row) => sum + row[metric], 0));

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
  <Tooltip.Provider delayDuration={0}>
    <div class="flex h-3 gap-0.5" aria-hidden="true">
      {#each sorted as row (row.label)}
        <Tooltip.Root bind:open={() => active === row.label, () => {}} disableCloseOnTriggerClick>
          <Tooltip.Trigger
            tabindex={-1}
            onclick={() => show(row.label)}
            onpointerenter={(event) => enter(event, row.label)}
            onpointerleave={leave}
            class={[
              "relative basis-0 rounded-sm transition-[flex-grow,opacity] duration-300",
              // The bar is too thin to tap, so touch screens get a taller tap area.
              "after:absolute after:inset-x-0 pointer-coarse:after:-inset-y-3",
              active && active !== row.label && "opacity-50",
              row[metric] > 0 && "min-w-1",
              row.color,
            ]}
            style="flex-grow: {row[metric] / (rowsTotal || 1)}" />
          <Tooltip.Portal>
            <Tooltip.Content
              class="z-50 pb-2"
              onInteractOutside={() => dismiss(row.label)}
              onpointerenter={(event) => enter(event, row.label)}
              onpointerleave={leave}>
              <StatTooltip
                label={row.label}
                color={row.color}
                statistic={row}
                {metric}
                share={share(row)}
                href={row.href} />
            </Tooltip.Content>
          </Tooltip.Portal>
        </Tooltip.Root>
      {/each}
    </div>
  </Tooltip.Provider>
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
