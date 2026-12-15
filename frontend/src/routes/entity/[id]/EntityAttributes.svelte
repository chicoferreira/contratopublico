<script lang="ts" module>
  export interface EntityAttributesData {
    country: string | null;
    region: string | null;
    entityType: string | null;
    activity: string | null;
    sme: boolean | null;
  }

  export function formatLocation(entity: EntityAttributesData) {
    return [entity.region, entity.country].filter(Boolean).join(", ") || null;
  }

  export function hasAttributes(entity: EntityAttributesData) {
    return !!(formatLocation(entity) || entity.entityType || entity.activity || entity.sme);
  }
</script>

<script lang="ts">
  import { Briefcase, Landmark, MapPin, Store, type LucideIcon } from "@lucide/svelte";

  const { entity, compact = false }: { entity: EntityAttributesData; compact?: boolean } = $props();
</script>

{#snippet attribute(Icon: LucideIcon, label: string, value: string | null)}
  {#if value}
    <span class="flex min-w-0 items-center gap-1.5" title={`${label}: ${value}`}>
      <Icon class={["shrink-0", compact ? "size-3" : "size-4"]} />
      <span class="truncate">{value}</span>
    </span>
  {/if}
{/snippet}

{@render attribute(MapPin, "Localização", formatLocation(entity))}
{@render attribute(Landmark, "Tipo de entidade", entity.entityType)}
{@render attribute(Briefcase, "Atividade", entity.activity)}
{@render attribute(Store, "Dimensão", entity.sme ? "Pequena ou média empresa" : null)}
