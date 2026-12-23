<script lang="ts">
  import ContractProcedureTypeBadge from "$lib/components/ContractProcedureTypeBadge.svelte";
  import { Badge } from "$lib/components/ui/badge";
  import { COMPETITION, PROCEDURE_TYPES } from "$lib/procedure-types";
  import { buildContractSearchUrl } from "$lib/search-params";
  import type {
    EntityRole,
    EntityRoleStatistics,
    EntityStatistic,
    ProcedureType,
  } from "$lib/types/api";
  import { Gavel } from "@lucide/svelte";
  import EntityBreakdown from "./EntityBreakdown.svelte";

  const {
    procedureTypes,
    total,
    role,
    entityId,
  }: {
    procedureTypes: EntityRoleStatistics["procedureTypes"];
    total: EntityStatistic;
    role: EntityRole;
    entityId: string;
  } = $props();

  const label = (type: ProcedureType | null) => {
    if (!type) return "Sem tipo de procedimento";
    const { title, subtitle } = PROCEDURE_TYPES[type];
    return subtitle ? `${title} · ${subtitle}` : title;
  };

  const color = (type: ProcedureType | null) =>
    type ? COMPETITION[PROCEDURE_TYPES[type].competition].dot : "bg-muted-foreground/40";

  const rows = $derived(
    procedureTypes.map((row) => ({
      ...row,
      label: label(row.type),
      color: color(row.type),
      href: row.type
        ? buildContractSearchUrl({ [role]: [entityId], procedureTypes: [row.type] })
        : undefined,
    })),
  );
</script>

<EntityBreakdown
  title="Procedimentos"
  icon={Gavel}
  {total}
  {rows}
  more={(count) => `Mais ${count} ${count === 1 ? "procedimento" : "procedimentos"}`}>
  {#snippet badge(row)}
    {#if row.type}
      <ContractProcedureTypeBadge type={row.type} />
    {:else}
      <Badge variant="secondary" class="h-6">Sem tipo de procedimento</Badge>
    {/if}
  {/snippet}
</EntityBreakdown>
