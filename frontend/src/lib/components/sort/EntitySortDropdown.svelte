<script lang="ts">
  import { BadgeEuro, Building, Files, FileText, Hash, type LucideIcon } from "@lucide/svelte";
  import type { Sort } from "$lib/types/api";
  import SortDropdown from "./SortDropdown.svelte";
  import SortMenuItem from "./SortMenuItem.svelte";

  let { sortBy = $bindable() }: { sortBy: Sort.SortBy<Sort.EntityField> } = $props();

  const LABELS: Record<Sort.EntityField, string> = {
    id: "Identificador",
    totalAmount: "Valor Total",
    contractingAmount: "Valor como Contratante",
    contractedAmount: "Valor como Contratada",
    totalCount: "Nº de Contratos",
    contractingCount: "Contratos como Contratante",
    contractedCount: "Contratos como Contratada",
  };
</script>

{#snippet group(
  Icon: LucideIcon,
  label: string,
  fields: { total: Sort.EntityField; contracting: Sort.EntityField; contracted: Sort.EntityField },
)}
  <SortMenuItem value={fields.total} {Icon} {label} />
  <SortMenuItem value={fields.contracting} Icon={FileText} label="Como Contratante" nested />
  <SortMenuItem value={fields.contracted} Icon={Building} label="Como Contratada" nested />
{/snippet}

<SortDropdown bind:sortBy labels={LABELS}>
  {@render group(BadgeEuro, "Valor Total", {
    total: "totalAmount",
    contracting: "contractingAmount",
    contracted: "contractedAmount",
  })}
  {@render group(Files, "Nº de Contratos", {
    total: "totalCount",
    contracting: "contractingCount",
    contracted: "contractedCount",
  })}
  <SortMenuItem value="id" Icon={Hash} label={LABELS.id} />
</SortDropdown>
