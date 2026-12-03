<script lang="ts">
  import InfoPopover from "$lib/components/InfoPopover.svelte";
  import * as Popover from "$lib/components/ui/popover/index.js";
  import type { EntityFoundNameEntry } from "$lib/types/api";
  import { formatContracts } from "$lib/utils";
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
    <InfoPopover title="Nomes no Portal BASE">
      <p>Nomes com que esta entidade aparece nos contratos publicados.</p>
      <ul class="bg-muted/50 space-y-1 rounded-md border px-3 py-2">
        {#each names as { name, count } (name)}
          <li class="flex items-baseline justify-between gap-4">
            <span class="text-foreground font-semibold">{name}</span>
            <span class="shrink-0 text-xs tabular-nums">
              {formatContracts(count)}
            </span>
          </li>
        {/each}
      </ul>
    </InfoPopover>
  </Popover.Content>
</Popover.Root>
