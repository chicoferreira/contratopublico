<script>
  let { children } = $props();
  import "../app.css";

  import { ModeWatcher } from "mode-watcher";
  import { NotebookText } from "@lucide/svelte";
  import Footer from "$lib/components/Footer.svelte";
  import HeaderMenu from "$lib/components/HeaderMenu.svelte";
  import HeaderNav from "$lib/components/HeaderNav.svelte";
  import NewFeatureToast from "$lib/components/NewFeatureToast.svelte";
</script>

<ModeWatcher synchronousModeChanges />

<div class="flex min-h-screen flex-col">
  <header class="bg-muted/60 border-y">
    <div class="container mx-auto flex flex-wrap items-center gap-x-8 px-4">
      <a href="/" class="flex items-center gap-2 py-4 transition-opacity hover:opacity-80 sm:py-5">
        <NotebookText class="size-6" />
        <span class="text-2xl font-semibold">Contrato Público</span>
      </a>

      <HeaderNav />

      <div class="ml-auto">
        <HeaderMenu />
      </div>
    </div>
  </header>

  <main class="container mx-auto flex flex-1 flex-col px-4 py-5">
    {@render children()}
  </main>

  <Footer />
</div>

<NewFeatureToast />
