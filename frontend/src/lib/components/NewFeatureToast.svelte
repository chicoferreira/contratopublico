<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import { X } from "@lucide/svelte";
  import { mode } from "mode-watcher";
  import { page } from "$app/state";
  import { isRecentFeature } from "$lib";
  import { Badge } from "$lib/components/ui/badge/index.js";
  import { Button } from "$lib/components/ui/button/index.js";
  import lightImage from "$lib/assets/entity-page-light.webp";
  import darkImage from "$lib/assets/entity-page-dark.webp";

  const ADDED_DATE = "2026-12-08";
  const STORAGE_KEY = "entity-page-toast-dismissed";
  const EXAMPLE_URL = "/entity/500051070";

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

{#if !dismissed && !page.route.id?.startsWith("/entity/")}
  <div
    role="status"
    transition:fly={{ y: 16, duration: 250 }}
    class="bg-popover fixed inset-x-4 bottom-4 z-50 space-y-2.5 rounded-xl border p-2.5 text-sm shadow-lg sm:left-auto sm:w-[22rem]">
    <Button
      variant="secondary"
      size="icon"
      aria-label="Fechar"
      onclick={dismiss}
      class="absolute top-4 right-4 size-7">
      <X />
    </Button>
    <img
      src={mode.current === "dark" ? darkImage : lightImage}
      alt="Página da entidade Município de Lisboa"
      width="1024"
      height="768"
      class="rounded-md border" />
    <div class="space-y-1.5 px-1">
      <div class="flex items-center gap-2">
        <Badge>Novo</Badge>
        <p class="font-semibold">Páginas de entidades</p>
      </div>
      <p class="text-muted-foreground">
        Clica no nome de uma entidade em qualquer contrato para a abrir.
      </p>
      <div class="flex justify-between">
        <a href={EXAMPLE_URL} onclick={dismiss} class="text-link font-medium hover:underline">
          Ver exemplo →
        </a>
        <a href="/changelog" class="text-muted-foreground hover:underline">Changelog</a>
      </div>
    </div>
  </div>
{/if}
