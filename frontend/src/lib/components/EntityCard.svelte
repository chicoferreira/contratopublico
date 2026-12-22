<script lang="ts">
  import Separator from "$lib/components/ui/separator/separator.svelte";
  import type { SearchedEntity } from "$lib/types/api";
  import EntityAttributes from "./EntityAttributes.svelte";
  import EntityOtherName from "./EntityOtherName.svelte";
  import EntityRoleStats from "./EntityRoleStats.svelte";
  import Highlighted from "./Highlighted.svelte";
  import NifPopover from "./NifPopover.svelte";
  import Card from "./Card.svelte";
  import SearchCardTitle from "./SearchCardTitle.svelte";

  let { entity }: { entity: SearchedEntity } = $props();
</script>

<Card class="grid items-center gap-x-8 gap-y-4 lg:grid-cols-[1fr_28rem] xl:grid-cols-[1fr_48rem]">
  <div class="min-w-0 space-y-1">
    <header class="space-y-1">
      <h3>
        <SearchCardTitle href="/entity/{encodeURIComponent(entity.id)}">
          <Highlighted content={entity.name} ranges={entity.matchingRanges.name} />
        </SearchCardTitle>
      </h3>
      <EntityOtherName {entity} />
    </header>
    <div class="text-muted-foreground flex flex-wrap items-center gap-x-3 text-xs/5">
      <NifPopover nif={entity.nif}>
        {#if entity.nif}
          NIF <Highlighted content={entity.nif} ranges={entity.matchingRanges.nif} />
        {:else}
          NIF não divulgado
        {/if}
      </NifPopover>
      <EntityAttributes {entity} compact matchingRanges={entity.matchingRanges} />
    </div>
  </div>

  <div class="grid gap-4 sm:grid-cols-[1fr_auto_1fr] sm:gap-6">
    <EntityRoleStats role="contracting" stats={entity.contracting} />
    <Separator orientation="vertical" class="hidden sm:block" />
    <EntityRoleStats role="contracted" stats={entity.contracted} />
  </div>
</Card>
