<script lang="ts">
  import * as Tabs from "$lib/components/ui/tabs/index.js";
  import { formatNumber } from "$lib/utils";
  import type { EntityRole } from "$lib/types/api";

  let {
    role = $bindable(),
    contractingCount,
    contractedCount,
  }: {
    role: EntityRole;
    contractingCount: number;
    contractedCount: number;
  } = $props();
</script>

<Tabs.Root bind:value={role}>
  <Tabs.List variant="line">
    <Tabs.Trigger value="contracting" disabled={!contractingCount} class="group gap-1">
      Como contratante
      <span class="text-muted-foreground group-hover:text-foreground transition-colors"
        >{formatNumber(contractingCount)}</span>
    </Tabs.Trigger>
    <Tabs.Trigger value="contracted" disabled={!contractedCount} class="group gap-1">
      Como contratada
      <span class="text-muted-foreground group-hover:text-foreground transition-colors"
        >{formatNumber(contractedCount)}</span>
    </Tabs.Trigger>
  </Tabs.List>
</Tabs.Root>
