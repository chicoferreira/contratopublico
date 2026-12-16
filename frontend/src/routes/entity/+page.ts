import { searchEntities } from "$lib";
import { parseEntitySearchParams } from "$lib/search-params";
import { getCachedStatistics } from "$lib/statistics";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ fetch, url }) => {
  const searchRequest = parseEntitySearchParams(url.searchParams);
  const [searchResult, statisticsResponse] = await Promise.all([
    searchEntities(searchRequest, fetch),
    getCachedStatistics(fetch),
  ]);

  return { searchRequest, searchResult, statisticsResponse };
};
