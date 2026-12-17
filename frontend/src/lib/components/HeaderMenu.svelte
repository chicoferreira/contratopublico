<script lang="ts">
  import {
    Bug,
    CodeXml,
    ExternalLink,
    Lightbulb,
    Menu,
    Monitor,
    Moon,
    Scale,
    Sparkles,
    Sun,
  } from "@lucide/svelte";
  import { flushSync, onMount } from "svelte";
  import { setMode, userPrefersMode } from "mode-watcher";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu/index.js";
  import * as Tabs from "$lib/components/ui/tabs/index.js";
  import { buttonVariants } from "$lib/components/ui/button/index.js";
  import NewBadge from "$lib/components/NewBadge.svelte";
  import { changelogVisit, loadChangelogVisit } from "$lib/changelogVisit.svelte";

  const THEMES = [
    { value: "light", label: "Claro", icon: Sun },
    { value: "dark", label: "Escuro", icon: Moon },
    { value: "system", label: "Sistema", icon: Monitor },
  ] as const;

  onMount(loadChangelogVisit);

  function changeMode(value: typeof userPrefersMode.current) {
    if (!document.startViewTransition) return setMode(value);
    document.startViewTransition(() => {
      setMode(value);
      flushSync();
    });
  }
</script>

{#snippet item(href: string, label: string, Icon: typeof Menu, external = false, isNew = false)}
  <DropdownMenu.Item class="cursor-pointer">
    {#snippet child({ props })}
      <a
        {href}
        target={external ? "_blank" : undefined}
        rel={external ? "noopener noreferrer" : undefined}
        {...props}>
        <Icon />
        {label}
        {#if isNew}
          <NewBadge class="ml-auto" />
        {/if}
        {#if external}
          <ExternalLink class="ml-auto size-3.5" />
        {/if}
      </a>
    {/snippet}
  </DropdownMenu.Item>
{/snippet}

<DropdownMenu.Root>
  <DropdownMenu.Trigger
    class={[buttonVariants({ variant: "outline", size: "icon" }), "relative"]}
    aria-label="Menu">
    <Menu />
    {#if changelogVisit.hasUnseen}
      <span class="bg-link absolute -top-1 -right-1 size-2.5 rounded-full"></span>
    {/if}
  </DropdownMenu.Trigger>
  <DropdownMenu.Content align="end" class="min-w-60">
    {@render item("/changelog", "Changelog", Sparkles, false, changelogVisit.hasUnseen)}
    <DropdownMenu.Separator />
    {@render item(
      "https://github.com/chicoferreira/contratopublico",
      "Código fonte",
      CodeXml,
      true,
    )}
    {@render item(
      "https://github.com/chicoferreira/contratopublico/issues/new?template=bug_report.md",
      "Reportar problema",
      Bug,
      true,
    )}
    {@render item(
      "https://github.com/chicoferreira/contratopublico/issues/new?template=feature_request.md",
      "Sugerir funcionalidade",
      Lightbulb,
      true,
    )}
    <DropdownMenu.Separator />
    {@render item("/privacy", "Termos e Privacidade", Scale)}
    <DropdownMenu.Separator />
    <Tabs.Root
      value={userPrefersMode.current}
      onValueChange={(value) => changeMode(value as typeof userPrefersMode.current)}
      class="p-1">
      <Tabs.List class="w-full">
        {#each THEMES as theme (theme.value)}
          <Tabs.Trigger value={theme.value}>
            <theme.icon />
            {theme.label}
          </Tabs.Trigger>
        {/each}
      </Tabs.List>
    </Tabs.Root>
  </DropdownMenu.Content>
</DropdownMenu.Root>

<style>
  /* Run the theme transition faster */
  :global(::view-transition-group(root)) {
    animation-duration: 100ms;
  }
</style>
