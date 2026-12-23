<script lang="ts" generics="T extends { id: string | number }">
  import { afterNavigate } from "$app/navigation";
  import type { ApiResult } from "$lib";
  import type { SearchResponse } from "$lib/types/api";
  import type { Snippet } from "svelte";
  import { fade } from "svelte/transition";
  import ErrorDisplay from "./ErrorDisplay.svelte";
  import NoSearchResults from "./NoSearchResults.svelte";
  import SlowDown from "./SlowDown.svelte";
  import SearchPagination from "./SearchPagination.svelte";

  let {
    result,
    page = $bindable(),
    emptyTitle,
    clearFilters,
    children,
    class: className,
  }: {
    result: ApiResult<SearchResponse<T>>;
    page: number;
    emptyTitle: string;
    clearFilters?: () => void;
    children: Snippet<[T]>;
    class?: string;
  } = $props();

  let results: HTMLDivElement;
  let scrollToResults = false;
  afterNavigate(() => {
    if (scrollToResults) {
      scrollToResults = false;
      results?.scrollIntoView({ behavior: "smooth" });
    }
  });

  $effect(() => {
    if (result.ok && result.data.totalPages > 0 && page > result.data.totalPages) {
      page = result.data.totalPages;
    }
  });
</script>

<div class={className} bind:this={results}>
  {#if !result.ok}
    {#if result.status === 429}
      <SlowDown />
    {:else}
      <ErrorDisplay message={result.message} />
    {/if}
  {:else}
    {@const { hits, total, hitsPerPage, totalPages } = result.data}
    {#if totalPages > 1}
      <SearchPagination bind:page {total} {hitsPerPage} />
    {/if}
    {#each hits as hit (hit.id)}
      <div in:fade={{ duration: 150 }}>
        {@render children(hit)}
      </div>
    {:else}
      <NoSearchResults title={emptyTitle} {clearFilters} />
    {/each}
    {#if totalPages > 1}
      <SearchPagination
        bind:page
        {total}
        {hitsPerPage}
        onPageChange={() => (scrollToResults = true)} />
    {/if}
  {/if}
</div>
