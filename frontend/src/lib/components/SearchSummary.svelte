<script lang="ts">
  import type { ApiResult } from "$lib";
  import type { SearchResponse } from "$lib/types/api";
  import { formatNumber } from "$lib/utils";
  import { fade } from "svelte/transition";
  import { Skeleton } from "$lib/components/ui/skeleton";

  let {
    result,
    loading,
    totalLabel,
  }: {
    result: ApiResult<SearchResponse<unknown>>;
    loading: boolean;
    totalLabel: { one: string; other: string };
  } = $props();
</script>

<div class="relative flex h-6 items-center" aria-live="polite">
  {#if loading}
    <div class="absolute" transition:fade={{ duration: 100 }}>
      <Skeleton class="h-[1em] w-[20em]" />
    </div>
  {:else if result.ok}
    {@const total = result.data.total}
    <p class="text-muted-foreground absolute" transition:fade={{ duration: 100 }}>
      {formatNumber(total)}
      {total === 1 ? totalLabel.one : totalLabel.other}
      em {result.data.elapsedMillis}ms
    </p>
  {/if}
</div>
