<script lang="ts">
  import NifPopover from "$lib/components/NifPopover.svelte";
  import PortalBaseLink from "$lib/components/PortalBaseLink.svelte";
  import type { EntityResponse } from "$lib/types/api";
  import EntityAttributes, { hasAttributes } from "$lib/components/EntityAttributes.svelte";
  import EntityNamesPopover from "./EntityNamesPopover.svelte";

  const { entity }: { entity: EntityResponse } = $props();

  const hasDetails = $derived(
    hasAttributes(entity) || entity.foundNames.length > 1 || entity.foundPortalIds.length > 0,
  );
</script>

<div class="space-y-0.5">
  <NifPopover
    nif={entity.nif}
    class="text-muted-foreground block w-fit text-sm font-semibold tracking-wide uppercase" />
  <h1 class="text-3xl leading-tight font-semibold break-words">{entity.name}</h1>
  {#if hasDetails}
    <div class="text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-1 text-sm">
      <EntityAttributes {entity} />
      {#if entity.foundNames.length > 1}
        <EntityNamesPopover names={entity.foundNames} />
      {/if}
      <PortalBaseLink type="entity" entries={entity.foundPortalIds} />
    </div>
  {/if}
</div>
