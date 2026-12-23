<script lang="ts">
  import { SearchX, X } from "@lucide/svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Empty from "$lib/components/ui/empty";

  let { title, clearFilters }: { title: string; clearFilters?: () => void } = $props();
</script>

<Empty.Root class="py-4">
  <Empty.Header>
    <Empty.Media variant="icon" class="size-10">
      <SearchX class="size-5" />
    </Empty.Media>
    <Empty.Title class="text-lg">{title}</Empty.Title>
    <Empty.Description>
      {#if clearFilters}
        Experimente remover alguns filtros ou usar termos mais gerais.
      {:else}
        Verifique se as palavras estão bem escritas ou experimente termos mais gerais.
      {/if}
    </Empty.Description>
  </Empty.Header>
  {#if clearFilters}
    <Empty.Content>
      <Button variant="outline" size="sm" onclick={clearFilters}>
        <X />
        Limpar filtros
      </Button>
    </Empty.Content>
  {/if}
</Empty.Root>
