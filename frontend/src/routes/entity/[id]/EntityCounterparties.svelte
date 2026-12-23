<script lang="ts">
  import { buildContractSearchUrl } from "$lib/search-params";
  import EntityName from "$lib/components/EntityName.svelte";
  import NifPopover from "$lib/components/NifPopover.svelte";
  import type {
    EntityCounterpartyStatistic,
    EntityCounterpartyTotal,
    EntityRole,
    EntityRoleStatistics,
    EntityStatistic,
  } from "$lib/types/api";
  import { formatEntities, formatPercentage } from "$lib/utils";
  import { formatMetric } from "./statistics";
  import { Building, BuildingComplex, ChevronDown } from "@lucide/svelte";
  import { blur, slide } from "svelte/transition";
  import EntityAttributes from "$lib/components/EntityAttributes.svelte";
  import SearchLink from "$lib/components/SearchLink.svelte";
  import EntityGridCard from "./EntityGridCard.svelte";
  import MetricTabs from "./MetricTabs.svelte";

  const {
    biggestCounterparties,
    frequentCounterparties,
    counterpartyTotal,
    total,
    role,
    entityId,
  }: {
    biggestCounterparties: EntityRoleStatistics["biggestCounterparties"];
    frequentCounterparties: EntityRoleStatistics["frequentCounterparties"];
    counterpartyTotal: EntityCounterpartyTotal;
    total: EntityStatistic;
    role: EntityRole;
    entityId: string;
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
</script>

{#snippet item(row: EntityCounterpartyStatistic)}
  <div class="flex items-center gap-3 py-2.5 first:pt-0 last:pb-0">
    <Building class="text-muted-foreground mt-1 hidden size-4 shrink-0 self-start sm:block" />
    <div class="min-w-0 flex-1">
      <EntityName id={row.id} name={row.name} />
      <div class="text-muted-foreground flex flex-wrap items-center gap-x-3 gap-y-0.5 text-xs">
        <NifPopover nif={row.nif} />
        <span class="hidden sm:contents">
          <EntityAttributes entity={row} compact />
        </span>
      </div>
    </div>
    <div class="flex shrink-0 flex-col items-end text-sm whitespace-nowrap tabular-nums">
      <span>
        <span class="font-semibold">{formatMetric(row[metric], metric)}</span>
        <span class="text-muted-foreground">· {share(row[metric])}</span>
      </span>
      <SearchLink
        href={buildContractSearchUrl({ [role]: [entityId], [otherRole]: [row.id] })}
        class="text-muted-foreground text-xs">
        Ver contratos
      </SearchLink>
    </div>
  </div>
{/snippet}

<EntityGridCard {title} icon={BuildingComplex}>
  {#snippet actions()}
    <MetricTabs bind:value={metric} />
  {/snippet}
  <div class="space-y-2">
    {#key metric}
      <div in:blur={{ duration: 300 }}>
        <div class="divide-y">
          {#each rows.slice(0, visible) as row (row.id)}
            {@render item(row)}
          {/each}
        </div>
        {#if open}
          <div class="pt-2.5" transition:slide={{ duration: 200 }}>
            <div class="divide-y border-t pt-2.5" transition:blur={{ duration: 200 }}>
              {#each rows.slice(visible) as row (row.id)}
                {@render item(row)}
              {/each}
              {#if restCount > 0}
                <div class="text-muted-foreground flex items-center gap-3 pt-2.5 sm:pl-7">
                  <div class="grid min-w-0 flex-1">
                    <span class="truncate font-medium">
                      {restCount === 1 ? "Outra" : "Outras"}
                      {formatEntities(restCount)}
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
        {open ? "Mostrar menos" : `Mais ${formatEntities(rows.length - visible)}`}
        <ChevronDown class={["size-3.5 transition-transform", open && "rotate-180"]} />
      </button>
    {/if}
  </div>
</EntityGridCard>
