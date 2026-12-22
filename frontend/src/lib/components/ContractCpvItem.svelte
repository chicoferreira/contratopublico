<script lang="ts">
  import { loadCpvTree } from "$lib/cpv";
  import { treePath, type Tree } from "$lib/tree";
  import { Tag } from "@lucide/svelte";
  import { onMount } from "svelte";
  import * as Breadcrumb from "$lib/components/ui/breadcrumb";
  import { cn } from "$lib/utils";
  import type { Cpv } from "$lib/types/api";
  import type { FieldRanges } from "$lib/highlight";
  import InfoPopoverItem from "./InfoPopoverItem.svelte";
  import Highlighted from "./Highlighted.svelte";

  let { cpv, ranges }: { cpv: Cpv; ranges: FieldRanges } = $props();

  let tree = $state.raw<Tree>();
  let picked = $state<string>();

  onMount(async () => {
    tree = await loadCpvTree();
  });

  const node = $derived(tree?.nodes.get(cpv.code));
  const path = $derived(node ? treePath(node).map((step) => step.id) : [cpv.code]);
  const selected = $derived(picked ?? cpv.code);
  const isOwn = $derived(selected === cpv.code);
</script>

<InfoPopoverItem icon={Tag}>
  {#snippet title()}
    <Breadcrumb.Root>
      <Breadcrumb.List class="gap-x-1 gap-y-0 font-normal">
        {#each path as code, i (code)}
          {#if i > 0}
            <Breadcrumb.Separator />
          {/if}
          <Breadcrumb.Item>
            <button
              type="button"
              aria-current={code === selected ? "true" : undefined}
              class={cn(
                "tabular-nums",
                code === selected ? "text-foreground" : "hover:text-foreground cursor-pointer",
                code === cpv.code && "font-semibold",
              )}
              onclick={() => (picked = code)}>
              {#if code === cpv.code}
                <Highlighted content={code} ranges={ranges["cpvs.code"]} />
              {:else}
                {code}
              {/if}
            </button>
          </Breadcrumb.Item>
        {/each}
      </Breadcrumb.List>
    </Breadcrumb.Root>
  {/snippet}
  {#if isOwn}
    <Highlighted content={cpv.designation} ranges={ranges["cpvs.designation"]} />
  {:else}
    {tree?.nodes.get(selected)?.name}
  {/if}
</InfoPopoverItem>
