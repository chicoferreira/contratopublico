<script lang="ts">
  import { getBaseGovContractUrl, getBaseGovEntityUrl } from "$lib";
  import InfoPopoverCountList from "$lib/components/InfoPopoverCountList.svelte";
  import Link from "$lib/components/Link.svelte";
  import * as Popover from "$lib/components/ui/popover/index.js";
  import { ChevronDown } from "@lucide/svelte";

  const {
    type,
    entries,
  }: { type: "contract" | "entity"; entries: { id: number; count?: number }[] } = $props();

  const getUrl = $derived(type === "contract" ? getBaseGovContractUrl : getBaseGovEntityUrl);
</script>

{#if entries.length === 1}
  <Link url={getUrl(entries[0].id)}>Versão original no Portal BASE</Link>
{:else if entries.length > 1}
  <Popover.Root>
    <Popover.Trigger
      class="text-link flex w-fit items-center gap-1.5 text-sm transition-opacity hover:underline hover:opacity-80">
      {entries.length} versões originais no Portal BASE
      <ChevronDown class="size-4" />
    </Popover.Trigger>
    <Popover.Content>
      <InfoPopoverCountList
        title="Entidades no Portal BASE"
        description="O Portal BASE tem várias entidades com este NIF. Esta página junta os contratos de todas elas."
        items={entries}
        key={(entry) => entry.id}>
        {#snippet label({ id })}
          <Link url={getUrl(id)}>Entidade #{id}</Link>
        {/snippet}
      </InfoPopoverCountList>
    </Popover.Content>
  </Popover.Root>
{/if}
