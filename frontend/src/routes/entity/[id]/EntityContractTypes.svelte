<script lang="ts">
  import ContractTypeBadge from "$lib/components/ContractTypeBadge.svelte";
  import { CONTRACT_TYPES } from "$lib/contract-types";
  import type { EntityRoleStatistics, EntityStatistic } from "$lib/types/api";
  import { Shapes } from "@lucide/svelte";
  import EntityBreakdown from "./EntityBreakdown.svelte";

  const {
    contractTypes,
    total,
  }: { contractTypes: EntityRoleStatistics["contractTypes"]; total: EntityStatistic } = $props();

  const rows = $derived(
    contractTypes.map((row) => {
      const { label, color } = CONTRACT_TYPES[row.type];
      return { ...row, label, color: `bg-current ${color}` };
    }),
  );
</script>

<EntityBreakdown
  title="Tipos de contrato"
  icon={Shapes}
  {total}
  {rows}
  more={(count) => `Mais ${count} ${count === 1 ? "tipo" : "tipos"}`}>
  {#snippet badge(row)}
    <ContractTypeBadge type={row.type} />
  {/snippet}
</EntityBreakdown>
