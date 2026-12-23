<script lang="ts">
  import "../app.css";

  import Search from "$lib/components/Search.svelte";
  import ContractCard from "$lib/components/ContractCard.svelte";
  import ContractSortDropdown from "$lib/components/sort/ContractSortDropdown.svelte";
  import { blur, slide } from "svelte/transition";
  import FiltersComponent from "$lib/components/filter/FiltersComponent.svelte";
  import FiltersDropdown from "$lib/components/filter/FiltersDropdown.svelte";
  import Insights from "$lib/components/Insights.svelte";
  import HeadMeta from "$lib/components/HeadMeta.svelte";
  import SearchResults from "$lib/components/SearchResults.svelte";
  import SearchSummary from "$lib/components/SearchSummary.svelte";
  import { buildContractSearchParams } from "$lib/search-params";
  import { DEFAULT_DESCRIPTION, searchMeta, SITE_NAME } from "$lib/meta";
  import { createSearch } from "$lib/search.svelte";

  let { data } = $props();
  const search = createSearch(() => data.searchRequest, buildContractSearchParams);
  const activeFiltersCount = $derived.by(
    () => Object.values(search.request.filters).filter((v) => v != null && v !== "").length,
  );
  const initialActiveFiltersCount = () => activeFiltersCount;
  let filtersOpen = $state(initialActiveFiltersCount() > 0);

  const meta = $derived(
    searchMeta(search.query, { title: SITE_NAME, description: DEFAULT_DESCRIPTION }),
  );
</script>

<HeadMeta {...meta} />

<div class="flex flex-1 flex-col space-y-4">
  <div class="space-y-2.5">
    <div class="space-y-0.5">
      <div class="text-2xl font-semibold">
        Procura por contratos públicos celebrados em Portugal
      </div>
      <Insights statistics={data.statisticsResponse} />
    </div>
    <Search
      bind:searchTerm={search.query}
      placeholder="Procura contratos pela sua descrição, identificador ou entidades..."
      mobilePlaceholder="Procura contratos pela sua descrição..." />

    <div class="flex flex-wrap justify-between gap-y-0.5">
      <div class="flex flex-wrap gap-2">
        <ContractSortDropdown bind:sortBy={search.request.sort} />
        <FiltersDropdown bind:filtersOpen filters={search.request.filters} />
      </div>
    </div>

    {#if filtersOpen}
      <div transition:slide={{ duration: 200 }}>
        <div transition:blur={{ duration: 200 }}>
          <FiltersComponent
            bind:filters={search.request.filters}
            {activeFiltersCount}
            bind:filtersOpen />
        </div>
      </div>
    {/if}

    <SearchSummary
      result={data.searchResult}
      loading={search.loading}
      totalLabel={{ one: "contrato encontrado", other: "contratos encontrados" }} />
  </div>
  <SearchResults
    class="flex flex-1 scroll-mt-2.5 flex-col space-y-4"
    result={data.searchResult}
    bind:page={search.request.page}
    emptyTitle="Nenhum contrato encontrado"
    clearFilters={activeFiltersCount > 0 ? () => (search.request.filters = {}) : undefined}>
    {#snippet children(contract)}
      <ContractCard {contract} />
    {/snippet}
  </SearchResults>
</div>
