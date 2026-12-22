<script lang="ts">
  import { itemRanges } from "$lib/highlight";
  import type { SearchedEntity } from "$lib/types/api";
  import Highlighted from "./Highlighted.svelte";

  let { entity }: { entity: SearchedEntity } = $props();

  const nameMatched = $derived(!!entity.matchingRanges.name?.length);
  const index = $derived(entity.matchingRanges.otherNames?.[0]?.indices?.[0]);
</script>

{#if !nameMatched && index !== undefined && entity.otherNames[index]}
  <p class="text-muted-foreground text-xs">
    Também aparece como
    <Highlighted
      class="text-foreground font-medium"
      content={entity.otherNames[index]}
      ranges={itemRanges(entity.matchingRanges, index).otherNames} />
  </p>
{/if}
