<script lang="ts">
  import * as Breadcrumb from "$lib/components/ui/breadcrumb/index.js";
  import * as Chart from "$lib/components/ui/chart/index.js";
  import { buildContractSearchUrl } from "$lib/search-params";
  import type { EntityDailyStatistic, EntityRole } from "$lib/types/api";
  import { formatMoneyRounded } from "$lib/utils";
  import { sumStatistics } from "./statistics";
  import { ChartColumn } from "@lucide/svelte";
  import {
    CalendarDate,
    endOfMonth,
    endOfYear,
    parseDate,
    startOfMonth,
    startOfYear,
  } from "@internationalized/date";
  import {
    BarChart,
    getTextRect,
    occlude,
    Text,
    Tooltip,
    type ChartState,
    type TextProps,
  } from "layerchart";
  import { untrack } from "svelte";
  import { cubicInOut, cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import EntityGridCard from "./EntityGridCard.svelte";
  import MetricTabs from "./MetricTabs.svelte";
  import StatTooltip from "./StatTooltip.svelte";
  import { TOOLTIP_CLOSE_DELAY, tooltipOwner } from "./tooltips.svelte";

  const id = $props.id();

  type View = { unit: "years" | "months" | "days"; start: CalendarDate; end: CalendarDate };

  const {
    daily,
    role,
    entityId,
  }: {
    daily: EntityDailyStatistic[];
    role: EntityRole;
    entityId: string;
  } = $props();

  let metric = $state<"amount" | "count">("amount");
  let selected = $state<View>();
  let context = $state<ChartState>();
  // The bar whose tooltip was opened by a tap. It stays open until a tap outside, and a second tap on
  // the bar drills down.
  let pinned = $state<string>();

  const rows = $derived(daily.map((row) => ({ ...row, date: parseDate(row.date) })));
  const years = $derived(rows.map((row) => row.date.year));
  const view = $derived<View>(
    selected ?? {
      unit: "years",
      start: new CalendarDate(Math.min(...years), 1, 1),
      end: new CalendarDate(Math.max(...years), 12, 31),
    },
  );

  const bars = $derived.by(() => {
    const result = [];
    let start = view.start;
    while (start.compare(view.end) <= 0) {
      const end = start.add({ [view.unit]: 1 });
      const inBar = rows.filter((row) => row.date.compare(start) >= 0 && row.date.compare(end) < 0);
      result.push({
        key: start.toString(),
        date: start,
        lastDate: end.subtract({ days: 1 }),
        ...sumStatistics(inBar),
      });
      start = end;
    }
    return result;
  });
  type Bar = (typeof bars)[number];

  const showMonths = (date: CalendarDate) =>
    (selected = { unit: "months", start: startOfYear(date), end: endOfYear(date) });
  const showDays = (date: CalendarDate) =>
    (selected = { unit: "days", start: startOfMonth(date), end: endOfMonth(date) });

  const canDrill = (bar?: { count: number }) => view.unit !== "days" && !!bar?.count;

  function drill(bar: Bar) {
    unpin();
    if (view.unit === "years") showMonths(bar.date);
    else showDays(bar.date);
  }

  function pin(event: MouseEvent, bar: Bar) {
    // The chart can't show another bar's tooltip while one is pinned.
    pinned = undefined;
    context?.tooltip.show(event, bar);
    pinned = bar.key;
  }

  function unpin() {
    pinned = undefined;
    context?.tooltip.hide();
  }

  function clickBar(event: MouseEvent, bar: Bar) {
    const isTap = pinned || context?.tooltip.pointerType === "touch";
    if (isTap && pinned !== bar.key) pin(event, bar);
    else if (canDrill(bar)) drill(bar);
  }

  function clickOutside(event: MouseEvent) {
    const target = event.target as Element;
    if (pinned && !target.closest(".lc-tooltip-rect, .lc-tooltip-root")) unpin();
  }

  const searchUrl = (bar: Bar) =>
    buildContractSearchUrl({
      [role]: entityId,
      startPublicationDate: bar.date.toString(),
      endPublicationDate: bar.lastDate.toString(),
    });

  const formatDate = (date: CalendarDate, options: Intl.DateTimeFormatOptions) =>
    date.toDate("UTC").toLocaleDateString("pt-PT", { timeZone: "UTC", ...options });

  const tickFormats = {
    years: { year: "numeric" },
    months: { month: "short" },
    days: { day: "numeric" },
  } as const;
  const tooltipFormats = {
    years: { year: "numeric" },
    months: { month: "long", year: "numeric" },
    days: { dateStyle: "long" },
  } as const;

  const compactNumber = new Intl.NumberFormat("pt-PT", {
    notation: "compact",
    maximumFractionDigits: 1,
  });
  const compactMoney = new Intl.NumberFormat("pt-PT", {
    notation: "compact",
    maximumFractionDigits: 1,
    style: "currency",
    currency: "EUR",
  });

  const formatCompact = (value: number) => {
    if (metric === "count") return compactNumber.format(value);
    return value < 100_000 ? formatMoneyRounded(value) : compactMoney.format(value / 100);
  };

  const labelHeight = 12;
  const labelStyle = { fontSize: `${labelHeight}px`, fontWeight: "600" } as CSSStyleDeclaration;
  const labelOffset = 8;

  const labelled = $derived.by(() => {
    if (!context?.width) return new Set<string>();
    const { xScale, yScale, padding } = context;
    const width = xScale.bandwidth!();
    const right = context.width + padding.right;
    const boxes = bars
      .filter((bar) => bar[metric])
      .flatMap((bar) => {
        const x = xScale(bar.key);
        const top = yScale(bar[metric]);
        const label = getTextRect(formatCompact(bar[metric]), x + width / 2, top - labelOffset, {
          style: labelStyle,
          textAnchor: "middle",
          verticalAnchor: "end",
        });
        const fits = label.x >= 0 && label.x + label.width <= right;
        return [
          { key: null, priority: Infinity, rect: { x, y: top, width, height: yScale(0) - top } },
          ...(fits ? [{ key: bar.key, priority: bar[metric], rect: label }] : []),
        ];
      });
    const visible = occlude(boxes, (box) => box.rect, { priority: (box) => box.priority });
    return new Set(visible.map((box) => box.key));
  });

  const tooltipGap = 8;

  // The tooltip opens above the bar and its label, or above the pointer when that is higher, as a
  // click meant for the bar would otherwise hit the link. It only moves when the bar changes, so
  // the pointer can reach it.
  const tooltipPosition = $derived.by(() => {
    const bar = context?.tooltip.data;
    if (!context || !bar) return;
    const { yScale, padding, tooltip } = context;
    const barTop = yScale(bar[metric]) + padding.top;
    const labelTop = labelled.has(bar.key) ? barTop - labelOffset - labelHeight : barTop;
    const pointerY = untrack(() => tooltip.y);
    const bottom = Math.min(labelTop, pointerY) - tooltipGap;
    return { offset: barTop - bottom, gapAbovePlot: Math.max(0, padding.top - bottom) };
  });
</script>

<svelte:document onclick={clickOutside} />

{#snippet barLabel({ data, textProps }: { data: { data: { key: string } }; textProps: TextProps })}
  {#if labelled.has(data.data.key)}
    <g class="font-semibold" in:fade|global={{ delay: 300, duration: 150 }}>
      <Text {...textProps} />
    </g>
  {/if}
{/snippet}

{#snippet crumb(label: string | number, onclick: () => void)}
  <Breadcrumb.Item>
    <Breadcrumb.Link>
      {#snippet child({ props })}
        <button type="button" class={[props.class, "cursor-pointer"]} {onclick}>
          {label}
        </button>
      {/snippet}
    </Breadcrumb.Link>
  </Breadcrumb.Item>
  <Breadcrumb.Separator />
{/snippet}

<EntityGridCard title="Evolução" icon={ChartColumn}>
  {#snippet subtitle()}
    <div class="grid text-sm">
      {#if view.unit === "years"}
        <p
          class="text-muted-foreground col-start-1 row-start-1"
          transition:fade={{ duration: 100 }}>
          <span class="pointer-coarse:hidden">Clique</span>
          <span class="not-pointer-coarse:hidden">Toque duas vezes</span>
          numa barra para ver os meses
        </p>
      {:else}
        <div class="col-start-1 row-start-1" transition:fade={{ duration: 100 }}>
          <Breadcrumb.Root>
            <Breadcrumb.List>
              {@render crumb("Todos os anos", () => (selected = undefined))}
              {#if view.unit === "days"}
                {@render crumb(view.start.year, () => showMonths(view.start))}
              {/if}
              <Breadcrumb.Page>
                {view.unit === "months"
                  ? view.start.year
                  : formatDate(view.start, { month: "long" })}
              </Breadcrumb.Page>
            </Breadcrumb.List>
          </Breadcrumb.Root>
        </div>
      {/if}
    </div>
  {/snippet}
  {#snippet actions()}
    <MetricTabs bind:value={metric} />
  {/snippet}
  <Chart.Container
    config={{}}
    onpointerenter={() => (tooltipOwner.id = id)}
    class={[
      "aspect-auto h-64",
      canDrill(context?.tooltip.data) && "[&_.lc-tooltip-rect]:cursor-pointer",
    ]}>
    <BarChart
      bind:context
      data={bars}
      x="key"
      yNice={4}
      padding={{ top: 20, right: 4, bottom: 20, left: (auto) => Math.max(auto, 56) }}
      series={[{ key: metric, color: "var(--primary)" }]}
      labels={{
        placement: "outside",
        offset: labelOffset,
        fill: "var(--muted-foreground)",
        format: formatCompact,
        key: (d) => `${metric} ${view.unit} ${d.key}`,
        children: barLabel,
      }}
      tooltipContext={{
        hideDelay: TOOLTIP_CLOSE_DELAY,
        locked: !!pinned,
        onclick: (event, { data }) => clickBar(event, data),
      }}
      props={{
        bars: {
          key: (d) => view.unit + d.key,
          stroke: "none",
          motion: { type: "tween", duration: 500, easing: cubicInOut },
        },
        xAxis: {
          format: (key: string) => formatDate(parseDate(key), tickFormats[view.unit]),
          tickOcclusion: true,
        },
        yAxis: { format: formatCompact, ticks: 4 },
        highlight: { area: { motion: { type: "tween", duration: 150, easing: cubicOut } } },
      }}>
      {#snippet tooltip()}
        <!-- The tooltip closes with a delay, so its bar can be gone after changing the view -->
        {#if tooltipOwner.id === id && bars.includes(context?.tooltip.data)}
          <Tooltip.Root
            x="data"
            y="data"
            anchor="bottom"
            yOffset={tooltipPosition?.offset}
            variant="none"
            motion="none"
            contained="window"
            pointerEvents>
            {#snippet children({ data })}
              <StatTooltip
                label={formatDate(data.date, tooltipFormats[view.unit])}
                statistic={data}
                {metric}
                href={data.count ? searchUrl(data) : undefined} />
              <!-- The bars ignore the pointer above the plot, so this keeps the tooltip open there -->
              <div
                class="absolute inset-x-0 top-full"
                style:height="{tooltipPosition?.gapAbovePlot}px">
              </div>
            {/snippet}
          </Tooltip.Root>
        {/if}
      {/snippet}
    </BarChart>
  </Chart.Container>
</EntityGridCard>
