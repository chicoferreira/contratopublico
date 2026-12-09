<script lang="ts">
  import InfoPopoverCountList from "$lib/components/InfoPopoverCountList.svelte";
  import * as Popover from "$lib/components/ui/popover/index.js";
  import type { EntityFoundNameEntry } from "$lib/types/api";
  import { TextAlignStart } from "@lucide/svelte";

  const { names }: { names: EntityFoundNameEntry[] } = $props();

  const otherCount = $derived(names.length - 1);
</script>

<Popover.Root>
  <Popover.Trigger
    class="decoration-border hover:text-foreground hover:decoration-foreground flex items-center gap-1.5 underline underline-offset-4 transition-colors">
    <TextAlignStart class="text-muted-foreground size-4" />
    Mais {otherCount}
    {otherCount === 1 ? "nome" : "nomes"}
  </Popover.Trigger>
  <Popover.Content>
    <InfoPopoverCountList
      title="Nomes no Portal BASE"
      description="Nomes com que esta entidade aparece nos contratos publicados."
      items={names}
      key={(entry) => entry.name}>
      {#snippet label({ name })}
        {name}
      {/snippet}
    </InfoPopoverCountList>
  </Popover.Content>
</Popover.Root>
