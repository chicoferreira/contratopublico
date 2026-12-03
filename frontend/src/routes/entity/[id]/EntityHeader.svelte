<script lang="ts">
  import NifPopover from "$lib/components/NifPopover.svelte";
  import PortalBaseLink from "$lib/components/PortalBaseLink.svelte";
  import type { EntityResponse } from "$lib/types/api";
  import { Briefcase, Landmark, MapPin, Store, type LucideIcon } from "@lucide/svelte";
  import EntityNamesPopover from "./EntityNamesPopover.svelte";

  const { entity }: { entity: EntityResponse } = $props();

  const location = $derived([entity.region, entity.country].filter(Boolean).join(", ") || null);
  const hasDetails = $derived(
    !!(
      location ||
      entity.entityType ||
      entity.activity ||
      entity.sme ||
      entity.foundNames.length > 1 ||
      entity.foundPortalIds.length
    ),
  );
</script>

{#snippet attribute(Icon: LucideIcon, label: string, value: string | null)}
  {#if value}
    <span class="flex items-center gap-1.5" title={label}>
      <Icon class="size-4" />
      {value}
    </span>
  {/if}
{/snippet}

<div class="space-y-0.5">
  <NifPopover
    nif={entity.nif}
    class="text-muted-foreground block w-fit text-sm font-semibold tracking-wide uppercase" />
  <h1 class="text-3xl leading-tight font-semibold break-words">{entity.name}</h1>
  {#if hasDetails}
    <div class="text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-1 text-sm">
      {@render attribute(MapPin, "Localização", location)}
      {@render attribute(Landmark, "Tipo de entidade", entity.entityType)}
      {@render attribute(Briefcase, "Atividade", entity.activity)}
      {@render attribute(Store, "Dimensão", entity.sme ? "Pequena ou média empresa" : null)}
      {#if entity.foundNames.length > 1}
        <EntityNamesPopover names={entity.foundNames} />
      {/if}
      <PortalBaseLink type="entity" entries={entity.foundPortalIds} />
    </div>
  {/if}
</div>
