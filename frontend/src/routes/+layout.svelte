<script>
  let { children } = $props();
  import "../app.css";

  import { ModeWatcher } from "mode-watcher";
  import { NotebookText } from "@lucide/svelte";
  import DarkModeToggle from "$lib/components/DarkModeToggle.svelte";
  import Footer from "$lib/components/Footer.svelte";
  import NewFeatureToast from "$lib/components/NewFeatureToast.svelte";
</script>

<ModeWatcher />

<div class="bg-background flex min-h-screen flex-col">
  <div class="bg-muted/60 border-y">
    <div class="container mx-auto px-4 py-5">
      <div class="flex justify-between">
        <a
          href="/"
          class="flex cursor-pointer items-center gap-3 transition-opacity hover:opacity-80">
          <NotebookText class="h-8 w-8" />
          <h1 class="text-primary-background text-3xl font-semibold">Contrato Público</h1>
        </a>

        <DarkModeToggle />
      </div>
    </div>
  </div>

  <main class="flex-1">
    <div class="container mx-auto">
      <div class="px-4 py-5">
        {@render children()}
      </div>
    </div>
  </main>

  <Footer />
</div>

<NewFeatureToast />
