<script lang="ts">
  import { BadgeEuro, CalendarDays, Hash, Signature } from "@lucide/svelte";
  import type { Sort } from "$lib/types/api";
  import SortDropdown from "./SortDropdown.svelte";
  import SortMenuItem from "./SortMenuItem.svelte";

  let { sortBy = $bindable() }: { sortBy: Sort.SortBy<Sort.ContractField> } = $props();

  const LABELS: Record<Sort.ContractField, string> = {
    id: "Identificador",
    publicationDate: "Data de Publicação",
    signingDate: "Data do Contrato",
    price: "Preço",
  };
</script>

<SortDropdown bind:sortBy labels={LABELS}>
  <SortMenuItem value="publicationDate" Icon={CalendarDays} label={LABELS.publicationDate} />
  <SortMenuItem value="signingDate" Icon={Signature} label={LABELS.signingDate} />
  <SortMenuItem value="price" Icon={BadgeEuro} label={LABELS.price} />
  <SortMenuItem value="id" Icon={Hash} label={LABELS.id} />
</SortDropdown>
