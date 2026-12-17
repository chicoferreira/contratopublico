<script lang="ts">
  import * as Popover from "$lib/components/ui/popover/index.js";
  import type { MatchingRange } from "$lib/types/api";
  import { cn } from "$lib/utils";
  import Highlighted from "./Highlighted.svelte";
  import InfoPopover from "./InfoPopover.svelte";

  const {
    id,
    name,
    nameRanges,
    index,
    title,
    class: className,
  }: {
    id: string | null;
    name: string;
    nameRanges?: MatchingRange[];
    index?: number;
    title?: string;
    class?: string;
  } = $props();
</script>

{#if id}
  <a href="/entity/{id}" {title} class={cn("font-medium wrap-anywhere hover:underline", className)}>
    <Highlighted content={name} ranges={nameRanges} {index} />
  </a>
{:else}
  <Popover.Root>
    <Popover.Trigger {title} class={cn("cursor-pointer font-medium wrap-anywhere", className)}>
      <!-- make this button inlined in other texts -->
      {#snippet child({ props })}
        <span role="button" tabindex="0" {...props}>
          <Highlighted content={name} ranges={nameRanges} {index} />
        </span>
      {/snippet}
    </Popover.Trigger>
    <Popover.Content>
      <InfoPopover title="Sem página de entidade">
        <p>
          A entidade não tem NIF nem identificador no Portal BASE então não é possível agrupar os
          seus contratos.
        </p>
      </InfoPopover>
    </Popover.Content>
  </Popover.Root>
{/if}
