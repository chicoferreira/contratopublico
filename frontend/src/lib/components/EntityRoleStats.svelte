<script lang="ts" module>
  import { Building, FileText } from "@lucide/svelte";

  const ROLES = {
    contracting: { Icon: FileText, label: "Como contratante" },
    contracted: { Icon: Building, label: "Como contratada" },
  };
</script>

<script lang="ts">
  import type { EntityStatistic } from "$lib/types/api";
  import { formatContracts, formatMoneyRounded } from "$lib/utils";

  let { role, stats }: { role: keyof typeof ROLES; stats: EntityStatistic | null } = $props();

  const { Icon, label } = $derived(ROLES[role]);
</script>

<div class="@container flex items-center gap-3">
  <Icon class="text-muted-foreground/80 size-6 shrink-0" />
  <div class="grid grow items-center gap-x-4 @xs:grid-cols-[1fr_auto]">
    <span class="text-muted-foreground/80 text-sm font-semibold uppercase">{label}</span>
    {#if stats}
      <span class="text-lg/tight font-semibold text-green-600 @xs:col-start-2 @xs:row-span-2">
        {formatMoneyRounded(stats.amount)}
      </span>
      <span class="leading-tight font-medium">{formatContracts(stats.count)}</span>
    {:else}
      <span
        class="text-muted-foreground hidden @xs:col-start-2 @xs:row-span-2 @xs:block"
        aria-hidden="true">
        —
      </span>
      <span class="text-muted-foreground font-medium">Sem contratos</span>
    {/if}
  </div>
</div>
