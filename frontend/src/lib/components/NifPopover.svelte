<script lang="ts">
  import * as Popover from "$lib/components/ui/popover/index.js";
  import { cn } from "$lib/utils";
  import type { Snippet } from "svelte";
  import InfoPopover from "./InfoPopover.svelte";
  import Link from "./Link.svelte";

  const {
    nif,
    class: className,
    children,
  }: {
    nif: string | null;
    class?: string;
    children?: Snippet;
  } = $props();
</script>

<Popover.Root>
  <Popover.Trigger
    class={cn("hover:text-foreground cursor-pointer text-left transition-colors", className)}>
    {#if children}
      {@render children()}
    {:else}
      {nif ? `NIF ${nif}` : "NIF não divulgado"}
    {/if}
  </Popover.Trigger>
  <Popover.Content>
    <InfoPopover title="Número de Identificação Fiscal (NIF)">
      <p>
        Número único usado para identificar uma pessoa ou entidade perante a Autoridade Tributária e
        Aduaneira.
      </p>
      {#if !nif}
        <p>
          O Portal BASE não divulga o NIF desta entidade. Acontece sobretudo com pessoas singulares,
          por proteção de dados (RGPD) <span class="whitespace-nowrap"
            >(<Link
              url="https://diariodarepublica.pt/dr/detalhe/lei/58-2019-123815982"
              showIcon={false}>Artigo 27.º da Lei n.º 58/2019</Link
            >)</span
          >, e com algumas entidades estrangeiras.
        </p>
      {/if}
    </InfoPopover>
  </Popover.Content>
</Popover.Root>
