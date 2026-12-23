<script lang="ts">
  import Search from "$lib/components/Search.svelte";
  import SearchResults from "$lib/components/SearchResults.svelte";
  import SearchSummary from "$lib/components/SearchSummary.svelte";
  import EntityCard from "$lib/components/EntityCard.svelte";
  import HeadMeta from "$lib/components/HeadMeta.svelte";
  import { buildEntitySearchParams } from "$lib/search-params";
  import { searchMeta, SITE_NAME } from "$lib/meta";
  import { createSearch } from "$lib/search.svelte";
  import EntitySortDropdown from "$lib/components/sort/EntitySortDropdown.svelte";
  import Insights from "$lib/components/Insights.svelte";

  let { data } = $props();
  const search = createSearch(() => data.searchRequest, buildEntitySearchParams);

  const meta = $derived(
    searchMeta(search.query, {
      title: `${SITE_NAME} - Entidades`,
      description:
        "Pesquisa as entidades que celebram contratos públicos em Portugal pelo seu nome ou NIF.",
    }),
  );
</script>

<HeadMeta {...meta} />

<div class="flex flex-1 flex-col space-y-4">
  <div class="space-y-2.5">
    <div class="space-y-0.5">
      <div class="text-2xl font-semibold">
        Procura por entidades que celebram contratos públicos em Portugal
      </div>
      <Insights statistics={data.statisticsResponse} />
    </div>
    <Search
      bind:searchTerm={search.query}
      placeholder="Procura entidades pelo seu nome ou NIF..." />
    <EntitySortDropdown bind:sortBy={search.request.sort} />
    <SearchSummary
      result={data.searchResult}
      loading={search.loading}
      totalLabel={{ one: "entidade encontrada", other: "entidades encontradas" }} />
  </div>

  <SearchResults
    class="flex flex-1 scroll-mt-2.5 flex-col space-y-4"
    result={data.searchResult}
    bind:page={search.request.page}
    emptyTitle="Nenhuma entidade encontrada">
    {#snippet children(entity)}
      <EntityCard {entity} />
    {/snippet}
  </SearchResults>
</div>
