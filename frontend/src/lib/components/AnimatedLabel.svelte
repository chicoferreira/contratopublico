<script lang="ts">
  import type { Snippet } from "svelte";
  import { fly } from "svelte/transition";

  let { key, children }: { key: unknown; children: Snippet } = $props();

  let rect = $state<DOMRectReadOnly>();

  const current = $derived(key);
  const branch = $derived({ key: current });
</script>

<span class="invisible absolute whitespace-nowrap" aria-hidden="true" bind:contentRect={rect}>
  {@render children()}
</span>
<span
  class="inline-grid min-w-0 justify-items-start overflow-hidden transition-[width] duration-200"
  style:width={rect && `${Math.ceil(rect.width)}px`}>
  {#key branch}
    <span
      class="whitespace-nowrap [grid-area:1/1]"
      in:fly={{ y: 8, duration: 200 }}
      out:fly={{ y: -8, duration: 200 }}>
      {@render children()}
    </span>
  {/key}
</span>
