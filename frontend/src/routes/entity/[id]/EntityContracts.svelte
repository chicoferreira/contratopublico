<script lang="ts">
  import { buildSearchParams, DEFAULT_SEARCH_REQUEST } from "$lib";
  import ContractProcedureTypeBadge from "$lib/components/ContractProcedureTypeBadge.svelte";
  import ContractTypeBadge from "$lib/components/ContractTypeBadge.svelte";
  import EntityName from "$lib/components/EntityName.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Tabs from "$lib/components/ui/tabs/index.js";
  import type { EntityContract } from "$lib/types/api";
  import { formatDate, formatMoneyRounded, formatNumber } from "$lib/utils";
  import { ArrowRight, Building, FileText, Search } from "@lucide/svelte";
  import { blur } from "svelte/transition";
  import EntityCard from "./EntityCard.svelte";

  const {
    biggestContracts,
    recentContracts,
    role,
    nif,
    count,
  }: {
    biggestContracts: EntityContract[];
    recentContracts: EntityContract[];
    role: "contracting" | "contracted";
    nif: string | null;
    count: number;
  } = $props();

  let sort = $state<"price" | "publicationDate">("price");
  const contracts = $derived(sort === "price" ? biggestContracts : recentContracts);
  const searchUrl = $derived(
    nif
      ? `/?${buildSearchParams({
          ...DEFAULT_SEARCH_REQUEST,
          sort: { field: sort, direction: "descending" },
          filters: { [role]: nif },
        })}`
      : undefined,
  );
</script>

<EntityCard title="Contratos" icon={FileText}>
  {#snippet actions()}
    <Tabs.Root bind:value={sort}>
      <Tabs.List>
        <Tabs.Trigger value="price">Mais caros</Tabs.Trigger>
        <Tabs.Trigger value="publicationDate">Mais recentes</Tabs.Trigger>
      </Tabs.List>
    </Tabs.Root>
  {/snippet}

  {#key sort}
    <ul class="space-y-4" in:blur={{ duration: 300 }}>
      {#each contracts as contract (contract.id)}
        {@const [counterparty, ...others] = contract.counterparties}
        <li class="flex flex-col gap-1.5 sm:flex-row sm:justify-between sm:gap-4">
          <div class="min-w-0 space-y-1">
            <a
              href="/contract/{contract.id}"
              title={contract.objectBriefDescription}
              class="line-clamp-2 leading-snug font-medium break-words hover:underline md:line-clamp-1">
              {contract.objectBriefDescription}
            </a>
            <div class="flex flex-wrap items-center gap-x-2 gap-y-1.5">
              {#if contract.procedureType}
                <ContractProcedureTypeBadge type={contract.procedureType} />
              {/if}
              {#each contract.contractTypes as type (type)}
                <ContractTypeBadge {type} mixed={contract.contractTypes.length > 1} />
              {/each}
              {#if counterparty}
                <span class="flex min-w-0 items-center gap-1.5 text-xs">
                  <Building class="text-muted-foreground hidden size-3.5 shrink-0 sm:block" />
                  <EntityName
                    id={counterparty.id}
                    name={counterparty.name}
                    title={counterparty.name}
                    class="truncate" />
                  {#if others.length}
                    <span class="text-muted-foreground shrink-0">e mais {others.length}</span>
                  {/if}
                </span>
              {/if}
            </div>
          </div>
          <div
            class="flex items-baseline gap-x-2 whitespace-nowrap tabular-nums sm:flex-col sm:items-end sm:self-center">
            {#if sort === "price"}
              <span class="font-semibold text-green-600">
                {formatMoneyRounded(contract.initialContractualPrice)}
              </span>
              <span class="text-muted-foreground text-xs"
                >{formatDate(contract.publicationDate)}</span>
            {:else}
              <span class="font-semibold">{formatDate(contract.publicationDate)}</span>
              <span class="text-xs text-green-600">
                {formatMoneyRounded(contract.initialContractualPrice)}
              </span>
            {/if}
          </div>
        </li>
      {/each}
    </ul>
  {/key}

  {#if searchUrl}
    <Button variant="outline" size="sm" href={searchUrl} class="mx-auto flex w-fit">
      <Search />
      Ver todos os {formatNumber(count)} contratos na pesquisa
      <ArrowRight />
    </Button>
  {/if}
</EntityCard>
