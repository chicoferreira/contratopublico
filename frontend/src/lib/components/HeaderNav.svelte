<script lang="ts">
  import { page } from "$app/state";

  const LINKS = [
    { href: "/", label: "Contratos", prefixes: ["/contract"] },
    { href: "/entity", label: "Entidades", prefixes: ["/entity"] },
  ];

  function isActive(link: (typeof LINKS)[number]) {
    const path = page.url.pathname;
    return path === link.href || link.prefixes.some((prefix) => path.startsWith(prefix));
  }
</script>

<!-- On mobile the links wrap to their own row below the logo. -->
<nav class="order-last flex w-full gap-6 self-stretch sm:order-none sm:w-auto">
  {#each LINKS as link (link.href)}
    <a
      href={link.href}
      aria-current={isActive(link) ? "page" : undefined}
      class="text-muted-foreground hover:text-foreground aria-[current=page]:text-foreground aria-[current=page]:border-foreground -mb-px flex items-center border-b-2 border-transparent py-2.5 font-medium transition-colors">
      {link.label}
    </a>
  {/each}
</nav>
