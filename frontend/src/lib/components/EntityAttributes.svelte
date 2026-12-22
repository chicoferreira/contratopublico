<script lang="ts" module>
  import type { EntityActivity, EntityType, MatchingRange } from "$lib/types/api";

  export interface EntityAttributesData {
    location: string | null;
    entityType: EntityType | null;
    activity: EntityActivity | null;
    sme: boolean | null;
  }

  export function hasAttributes(entity: EntityAttributesData) {
    return !!(entity.location || entity.entityType || entity.activity || entity.sme);
  }
</script>

<script lang="ts">
  import { Briefcase, Landmark, MapPin, Store, type LucideIcon } from "@lucide/svelte";
  import { ENTITY_ACTIVITIES, ENTITY_TYPES } from "$lib/entity-types";
  import Highlighted from "./Highlighted.svelte";

  const {
    entity,
    compact = false,
    matchingRanges = {},
  }: {
    entity: EntityAttributesData;
    compact?: boolean;
    matchingRanges?: Record<string, MatchingRange[]>;
  } = $props();

  const entityType = $derived(entity.entityType && ENTITY_TYPES[entity.entityType]);
  const activity = $derived(entity.activity && ENTITY_ACTIVITIES[entity.activity]);
</script>

{#snippet attribute(
  Icon: LucideIcon,
  label: string,
  value: string | null,
  ranges?: MatchingRange[],
)}
  {#if value}
    <span class="flex min-w-0 items-center gap-1.5" title={`${label}: ${value}`}>
      <Icon class={["shrink-0", compact ? "size-3" : "size-4"]} />
      <Highlighted class="truncate" content={value} {ranges} />
    </span>
  {/if}
{/snippet}

{@render attribute(MapPin, "Localização", entity.location, matchingRanges.location)}
{@render attribute(Landmark, "Tipo de entidade", entityType, matchingRanges.entityTypeLabel)}
{@render attribute(Briefcase, "Atividade", activity, matchingRanges.activityLabel)}
{@render attribute(Store, "Dimensão", entity.sme ? "Pequena ou média empresa" : null)}
