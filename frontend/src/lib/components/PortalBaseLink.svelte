<script lang="ts">
  import { getBaseGovContractUrl, getBaseGovEntityUrl } from "$lib";
  import InfoPopover from "$lib/components/InfoPopover.svelte";
  import Link from "$lib/components/Link.svelte";
  import * as Popover from "$lib/components/ui/popover/index.js";
  import { formatContracts } from "$lib/utils";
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
      <InfoPopover title="Entidades no Portal BASE">
        <p>
          O Portal BASE tem várias entidades com este NIF. Esta página junta os contratos de todas
          elas.
        </p>
        <ul class="bg-muted/50 space-y-1 rounded-md border px-3 py-2">
          {#each entries as { id, count } (id)}
            <li class="flex items-baseline justify-between gap-4">
              <Link url={getUrl(id)} class="font-semibold">Entidade #{id}</Link>
              {#if count !== undefined}
                <span class="shrink-0 text-xs tabular-nums">
                  {formatContracts(count)}
                </span>
              {/if}
            </li>
          {/each}
        </ul>
      </InfoPopover>
    </Popover.Content>
  </Popover.Root>
{/if}
