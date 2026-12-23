<script lang="ts">
  import type { Cpv } from "$lib/types/api";
  import type { FieldRanges } from "$lib/highlight";
  import { cn, formatMoney } from "$lib/utils";
  import { Tag } from "@lucide/svelte";
  import InfoBadge from "./InfoBadge.svelte";
  import ContractCpvItem from "./ContractCpvItem.svelte";
  import Highlighted from "./Highlighted.svelte";
  import Link from "./Link.svelte";

  let {
    cpv,
    main,
    ranges = {},
    value = null,
    iconClass,
    designationClass,
  }: {
    cpv: Cpv;
    main?: boolean;
    ranges?: FieldRanges;
    value?: number | null;
    iconClass?: string;
    designationClass?: string;
  } = $props();
</script>

<InfoBadge title="Vocabulário Comum para os Contratos Públicos (CPV)" variant="secondary">
  {#snippet badge()}
    <Tag class={cn("shrink-0", iconClass)} aria-hidden="true" />
    <Highlighted content={cpv.code} ranges={ranges["cpvs.code"]} />
    <Highlighted
      class={cn("text-muted-foreground max-w-48 truncate font-normal", designationClass)}
      content={cpv.designation}
      ranges={ranges["cpvs.designation"]} />
    {#if value !== null}
      <span class="text-green-700 tabular-nums dark:text-green-600">{formatMoney(value)}</span>
    {/if}
  {/snippet}
  <p>
    Sistema que classifica e identifica a categoria dos contratos públicos, tornando as referências
    usadas pelas entidades mais padronizadas.
  </p>
  <ContractCpvItem {cpv} {ranges} />
  {#if main !== undefined}
    <p>
      É {main ? "o CPV principal" : "um CPV complementar"} deste contrato{#if value !== null}, no
        valor de <span class="text-foreground font-semibold whitespace-nowrap tabular-nums"
          >{formatMoney(value)}</span
        >{/if}.
    </p>
  {/if}
  <Link url="https://ted.europa.eu/pt/simap/cpv" title="Saiba mais sobre o CPV">
    Saiba mais sobre CPVs
  </Link>
</InfoBadge>
