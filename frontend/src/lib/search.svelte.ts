import { goto } from "$app/navigation";
import { untrack } from "svelte";

const NAVIGATION_DELAY_MS = 250;

/**
 * Keeps a search request in sync with the URL: edits navigate to the new search after a short
 * delay, and navigations the user makes (like going back) replace the edited request.
 * Only page changes add a history entry, so going back returns to the previous page.
 */
export function createSearch<T extends { query: string; page: number }>(
  getLoadedRequest: () => T,
  buildParams: (request: T) => URLSearchParams,
) {
  const toSearch = (request: T) => buildParams(request).toString();

  let request = $state({ ...getLoadedRequest() });
  let loading = $state(false);
  const search = $derived(toSearch(request));
  // The search in the URL, or the one being navigated to.
  let urlSearch = search;

  $effect(() => {
    const loadedRequest = getLoadedRequest();
    const loadedSearch = toSearch(loadedRequest);
    // A response to our own navigation may arrive after the user has typed more.
    if (loadedSearch !== urlSearch) {
      urlSearch = loadedSearch;
      request = { ...loadedRequest };
    }
    loading = untrack(() => search) !== loadedSearch;
  });

  $effect(() => {
    const target = search;
    if (target === urlSearch) return;
    const timeout = setTimeout(() => navigate(target), NAVIGATION_DELAY_MS);
    return () => clearTimeout(timeout);
  });

  async function navigate(target: string) {
    loading = true;
    urlSearch = target;
    try {
      await goto(target ? `?${target}` : window.location.pathname, {
        replaceState: request.page === getLoadedRequest().page,
        keepFocus: true,
        noScroll: true,
      });
    } catch (error) {
      if (urlSearch !== target) return;
      urlSearch = toSearch(getLoadedRequest());
      loading = false;
      console.error("Navigation error:", error);
    }
  }

  return {
    get request() {
      return request;
    },
    get loading() {
      return loading;
    },
    get query() {
      return request.query;
    },
    set query(value: string) {
      request.query = value;
      request.page = 1;
    },
  };
}
