<script lang="ts">
  import Input from "$lib/components/ui/input/input.svelte";
  import { Search as SearchIcon } from "@lucide/svelte";
  import { onMount } from "svelte";
  import { MAX_QUERY_LENGTH } from "$lib";

  let {
    searchTerm = $bindable(),
    placeholder,
    mobilePlaceholder = placeholder,
  }: { searchTerm: string; placeholder: string; mobilePlaceholder?: string } = $props();

  let inputElement = $state<HTMLInputElement | null>(null);

  function handleKeyPress(event: KeyboardEvent) {
    if (event.key === " ") return;

    const activeElement = document.activeElement;
    const hasFocusedElement =
      activeElement &&
      activeElement !== document.body &&
      activeElement !== document.documentElement;

    if (inputElement && !hasFocusedElement) {
      inputElement.focus();
    }
  }

  onMount(() => {
    document.addEventListener("keypress", handleKeyPress);
    return () => {
      document.removeEventListener("keypress", handleKeyPress);
    };
  });
</script>

<div class="relative">
  <div class="pointer-events-none absolute inset-y-0 left-0 flex items-center pl-3">
    <SearchIcon class="text-muted-foreground h-4 w-4" />
  </div>
  <!-- only shown on small screens -->
  <Input
    class="h-12 pl-9 text-lg md:hidden md:text-lg"
    type="text"
    placeholder={mobilePlaceholder}
    aria-label={mobilePlaceholder}
    maxlength={MAX_QUERY_LENGTH}
    bind:value={searchTerm}
    bind:ref={inputElement} />
  <!-- only shown on large screens -->
  <Input
    class="hidden h-12 pl-9 text-lg md:block md:text-lg"
    type="text"
    {placeholder}
    aria-label={placeholder}
    maxlength={MAX_QUERY_LENGTH}
    bind:value={searchTerm}
    bind:ref={inputElement} />
</div>
