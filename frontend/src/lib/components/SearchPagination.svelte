<script lang="ts">
  import { page as appPage } from "$app/state";
  import * as Pagination from "$lib/components/ui/pagination/index.js";

  let {
    page = $bindable(),
    total,
    hitsPerPage,
    onPageChange,
  }: {
    page: number;
    total: number;
    hitsPerPage: number;
    onPageChange?: (newPage: number) => void;
  } = $props();

  function getPage() {
    return page;
  }

  function setPage(newPage: number) {
    onPageChange?.(newPage);
    page = newPage;
  }

  function pageUrl(newPage: number) {
    const params = new URLSearchParams(appPage.url.search);
    params.set("page", String(newPage));
    return `?${params}`;
  }

  function onclick(event: MouseEvent, newPage: number) {
    // Let the browser open the page in a new tab or window
    if (event.ctrlKey || event.metaKey || event.shiftKey) return;
    event.preventDefault();
    setPage(newPage);
  }
</script>

<Pagination.Root count={total} perPage={hitsPerPage} bind:page={getPage, setPage}>
  {#snippet children({ pages, currentPage })}
    <Pagination.Content>
      <Pagination.Item>
        <Pagination.PrevButton />
      </Pagination.Item>
      {#each pages as page, i (page.key)}
        {#if page.type === "ellipsis"}
          <Pagination.Item>
            <Pagination.Ellipsis />
          </Pagination.Item>
        {:else}
          <!-- Hide pages next to the ellipsis on small screens -->
          {@const nextToEllipsis =
            i > 0 &&
            i < pages.length - 1 &&
            (pages[i - 1].type === "ellipsis" || pages[i + 1].type === "ellipsis")}
          <Pagination.Item class={nextToEllipsis ? "max-sm:hidden" : undefined}>
            <Pagination.Link
              {page}
              isActive={currentPage === page.value}
              size="default"
              class="hover:bg-muted-foreground/20 dark:hover:bg-muted-foreground/30 h-11 min-w-11 px-1.5">
              {#snippet child({ props })}
                <a
                  {...props}
                  type={undefined}
                  href={pageUrl(page.value)}
                  aria-label="Página {page.value}"
                  onclick={(event) => onclick(event, page.value)}>
                  {page.value}
                </a>
              {/snippet}
            </Pagination.Link>
          </Pagination.Item>
        {/if}
      {/each}
      <Pagination.Item>
        <Pagination.NextButton />
      </Pagination.Item>
    </Pagination.Content>
  {/snippet}
</Pagination.Root>
