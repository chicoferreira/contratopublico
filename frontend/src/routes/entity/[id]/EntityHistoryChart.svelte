<script lang="ts">
  import * as Breadcrumb from "$lib/components/ui/breadcrumb/index.js";
  import * as Chart from "$lib/components/ui/chart/index.js";
  import StatTooltip from "$lib/components/StatTooltip.svelte";
  import type { EntityDailyStatistic } from "$lib/types/api";
  import { formatContracts, formatMoneyRounded } from "$lib/utils";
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
  import { cubicInOut, cubicOut } from "svelte/easing";
  import { fade } from "svelte/transition";
  import EntityGridCard from "./EntityGridCard.svelte";
  import MetricTabs from "./MetricTabs.svelte";

  type View = { unit: "years" | "months" | "days"; start: CalendarDate; end: CalendarDate };

  const { daily }: { daily: EntityDailyStatistic[] } = $props();

  let metric = $state<"amount" | "count">("amount");
  let selected = $state<View>();
  let context = $state<ChartState>();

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
      result.push({ key: start.toString(), date: start, ...sumStatistics(inBar) });
      start = end;
    }
    return result;
  });

  const showMonths = (date: CalendarDate) =>
    (selected = { unit: "months", start: startOfYear(date), end: endOfYear(date) });
  const showDays = (date: CalendarDate) =>
    (selected = { unit: "days", start: startOfMonth(date), end: endOfMonth(date) });

  const canDrill = (bar?: { count: number }) => view.unit !== "days" && !!bar?.count;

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

  const labelStyle = { fontSize: "12px", fontWeight: "600" } as CSSStyleDeclaration;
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
</script>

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
          Clique numa barra para ver os meses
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
        onclick: (_, { data }) => {
          if (!canDrill(data)) return;
          if (view.unit === "years") showMonths(data.date);
          else showDays(data.date);
        },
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
        <Tooltip.Root variant="none" motion="none" contained="window">
          {#snippet children({ data })}
            {@const amount = formatMoneyRounded(data.amount)}
            {@const count = formatContracts(data.count)}
            <StatTooltip
              label={formatDate(data.date, tooltipFormats[view.unit])}
              value={metric === "amount" ? amount : count}
              detail={metric === "amount" ? count : amount} />
          {/snippet}
        </Tooltip.Root>
      {/snippet}
    </BarChart>
  </Chart.Container>
</EntityGridCard>
