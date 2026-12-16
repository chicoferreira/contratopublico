import { searchContracts } from "$lib";
import { parseContractSearchParams } from "$lib/search-params";
import { getCachedStatistics } from "$lib/statistics";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ fetch, url }) => {
  const searchRequest = parseContractSearchParams(url.searchParams);
  const [searchResult, statisticsResponse] = await Promise.all([
    searchContracts(searchRequest, fetch),
    getCachedStatistics(fetch),
  ]);

  return { searchRequest, searchResult, statisticsResponse };
};
