<script lang="ts" module>
  export interface EntityAttributesData {
    location: string | null;
    entityType: string | null;
    activity: string | null;
    sme: boolean | null;
  }

  export function hasAttributes(entity: EntityAttributesData) {
    return !!(entity.location || entity.entityType || entity.activity || entity.sme);
  }
</script>

<script lang="ts">
  import { Briefcase, Landmark, MapPin, Store, type LucideIcon } from "@lucide/svelte";
  import type { MatchingRange } from "$lib/types/api";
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
{@render attribute(Landmark, "Tipo de entidade", entity.entityType, matchingRanges.entityType)}
{@render attribute(Briefcase, "Atividade", entity.activity, matchingRanges.activity)}
{@render attribute(Store, "Dimensão", entity.sme ? "Pequena ou média empresa" : null)}
