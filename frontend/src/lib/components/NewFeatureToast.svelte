<script lang="ts">
  import { onMount } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import { fly } from "svelte/transition";
  import { ArrowRight, X } from "@lucide/svelte";
  import { mode } from "mode-watcher";
  import { page } from "$app/state";
  import { isRecentFeature } from "$lib";
  import NewBadge from "$lib/components/NewBadge.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import lightImage from "$lib/assets/entity-search-light.webp";
  import darkImage from "$lib/assets/entity-search-dark.webp";

  const ADDED_DATE = "2026-12-17";
  const STORAGE_KEY = "entity-search-toast-dismissed";
  const EXAMPLE_URL = "/entity";

  const showImage = new MediaQuery("min-width: 40rem");

  let dismissed = $state(true);

  onMount(() => {
    try {
      if (!isRecentFeature(ADDED_DATE)) {
        localStorage.removeItem(STORAGE_KEY);
        return;
      }
      dismissed = localStorage.getItem(STORAGE_KEY) !== null;
    } catch {
      dismissed = false;
    }
  });

  function dismiss() {
    dismissed = true;
    try {
      localStorage.setItem(STORAGE_KEY, "1");
    } catch {}
  }
</script>

{#if !dismissed && page.route.id !== "/entity"}
  <div
    role="status"
    transition:fly={{ y: 16, duration: 250 }}
    class="bg-popover fixed inset-x-4 bottom-4 z-50 space-y-2.5 rounded-xl border p-2.5 text-sm shadow-lg sm:left-auto sm:w-[22rem]">
    <Button
      variant="secondary"
      size="icon"
      aria-label="Fechar"
      onclick={dismiss}
      class="absolute top-1.5 right-1.5 size-7 sm:top-4 sm:right-4">
      <X />
    </Button>
    {#if showImage.current}
      <img
        src={mode.current === "dark" ? darkImage : lightImage}
        alt="Pesquisa de entidades"
        width="1024"
        height="768"
        class="rounded-md border" />
    {/if}
    <div class="space-y-1.5 px-1">
      <div class="flex items-center gap-2">
        <NewBadge />
        <p class="font-semibold">Pesquisa de entidades</p>
      </div>
      <p class="text-muted-foreground">
        Pesquisa entidades como já se faz com os contratos na nova página.
      </p>
      <div class="flex justify-between">
        <a
          href={EXAMPLE_URL}
          onclick={dismiss}
          class="text-link inline-flex items-center gap-0.5 font-medium hover:underline">
          Experimentar <ArrowRight class="size-4" />
        </a>
        <a href="/changelog" class="text-muted-foreground hover:underline">Changelog</a>
      </div>
    </div>
  </div>
{/if}
