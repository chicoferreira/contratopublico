<script lang="ts">
  import { buildSearchParams, DEFAULT_SEARCH_REQUEST } from "$lib";
  import EntityName from "$lib/components/EntityName.svelte";
  import NifPopover from "$lib/components/NifPopover.svelte";
  import type {
    EntityCounterpartyStatistic,
    EntityCounterpartyTotal,
    EntityRoleStatistics,
    EntityStatistic,
  } from "$lib/types/api";
  import { formatNumber, formatPercentage } from "$lib/utils";
  import { formatMetric } from "./statistics";
  import { ArrowRight, Building, BuildingComplex, ChevronDown } from "@lucide/svelte";
  import { blur, slide } from "svelte/transition";
  import EntityCard from "./EntityCard.svelte";
  import MetricTabs from "./MetricTabs.svelte";

  const {
    biggestCounterparties,
    frequentCounterparties,
    counterpartyTotal,
    total,
    role,
    nif,
  }: {
    biggestCounterparties: EntityRoleStatistics["biggestCounterparties"];
    frequentCounterparties: EntityRoleStatistics["frequentCounterparties"];
    counterpartyTotal: EntityCounterpartyTotal;
    total: EntityStatistic;
    role: "contracting" | "contracted";
    nif: string | null;
  } = $props();

  const visible = 5;

  let metric = $state<"amount" | "count">("amount");
  let open = $state(false);

  const title = $derived(
    role === "contracting" ? "Entidades contratadas" : "Entidades contratantes",
  );
  const otherRole = $derived(role === "contracting" ? "contracted" : "contracting");
  const rows = $derived(metric === "amount" ? biggestCounterparties : frequentCounterparties);
  const restCount = $derived(counterpartyTotal.entities - rows.length);
  const restValue = $derived(
    counterpartyTotal[metric] - rows.reduce((sum, row) => sum + row[metric], 0),
  );

  const share = (value: number) => formatPercentage(total[metric] ? value / total[metric] : 0);
  // TODO: show the link when either entity has no NIF, once the search can filter by entity_id
  const searchUrl = (counterpartyNif: string | null) =>
    nif && counterpartyNif
      ? `/?${buildSearchParams({ ...DEFAULT_SEARCH_REQUEST, filters: { [role]: nif, [otherRole]: counterpartyNif } })}`
      : undefined;
</script>

{#snippet item(row: EntityCounterpartyStatistic)}
  {@const href = searchUrl(row.nif)}
  <div class="flex items-center gap-3">
    <Building class="text-muted-foreground mt-1 hidden size-4 shrink-0 self-start sm:block" />
    <div class="min-w-0 flex-1">
      <EntityName id={row.id} name={row.name} />
      <div class="text-muted-foreground text-xs">
        <NifPopover nif={row.nif} />
      </div>
    </div>
    <div class="flex shrink-0 flex-col items-end text-sm whitespace-nowrap tabular-nums">
      <span>
        <span class="font-semibold">{formatMetric(row[metric], metric)}</span>
        <span class="text-muted-foreground">· {share(row[metric])}</span>
      </span>
      {#if href}
        <a
          {href}
          class="text-muted-foreground hover:text-foreground flex items-center gap-0.5 text-xs hover:underline">
          Ver contratos
          <ArrowRight class="size-3" />
        </a>
      {/if}
    </div>
  </div>
{/snippet}

<EntityCard {title} icon={BuildingComplex}>
  {#snippet actions()}
    <MetricTabs bind:value={metric} />
  {/snippet}
  <div class="space-y-2">
    {#key metric}
      <div in:blur={{ duration: 300 }}>
        <div class="space-y-3">
          {#each rows.slice(0, visible) as row (row.id)}
            {@render item(row)}
          {/each}
        </div>
        {#if open}
          <div transition:slide={{ duration: 200 }}>
            <div class="space-y-3 pt-3" transition:blur={{ duration: 200 }}>
              {#each rows.slice(visible) as row (row.id)}
                {@render item(row)}
              {/each}
              {#if restCount > 0}
                <div class="text-muted-foreground flex items-center gap-3 sm:pl-7">
                  <div class="grid min-w-0 flex-1">
                    <span class="truncate font-medium">
                      Outras {formatNumber(restCount)} entidades
                    </span>
                    <span class="text-xs">Não listadas individualmente</span>
                  </div>
                  <span class="shrink-0 text-sm whitespace-nowrap tabular-nums">
                    {formatMetric(restValue, metric)} · {share(restValue)}
                  </span>
                </div>
              {/if}
            </div>
          </div>
        {/if}
      </div>
    {/key}
    {#if rows.length > visible}
      <button
        type="button"
        aria-expanded={open}
        onclick={() => (open = !open)}
        class="text-muted-foreground hover:text-foreground mx-auto flex w-fit cursor-pointer items-center gap-0.5 text-xs font-medium transition-colors">
        {open ? "Mostrar menos" : `Mais ${rows.length - visible} entidades`}
        <ChevronDown class={["size-3.5 transition-transform", open && "rotate-180"]} />
      </button>
    {/if}
  </div>
</EntityCard>
