import { searchEntities } from "$lib";
import { buildEntitySearchParams, parseEntitySearchParams } from "$lib/search-params";
import { getCachedStatistics } from "$lib/statistics";
import { redirect } from "@sveltejs/kit";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ fetch, url }) => {
  const searchRequest = parseEntitySearchParams(url.searchParams);
  const [searchResult, statisticsResponse] = await Promise.all([
    searchEntities(searchRequest, fetch),
    getCachedStatistics(fetch),
  ]);

  const lastPage = searchResult.ok ? searchResult.data.totalPages : 0;
  if (lastPage > 0 && searchRequest.page > lastPage) {
    redirect(307, `?${buildEntitySearchParams({ ...searchRequest, page: lastPage })}`);
  }

  return { searchRequest, searchResult, statisticsResponse };
};
