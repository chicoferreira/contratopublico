import { searchContracts } from "$lib";
import { buildContractSearchParams, parseContractSearchParams } from "$lib/search-params";
import { getCachedStatistics } from "$lib/statistics";
import { redirect } from "@sveltejs/kit";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ fetch, url }) => {
  const searchRequest = parseContractSearchParams(url.searchParams);
  const [searchResult, statisticsResponse] = await Promise.all([
    searchContracts(searchRequest, fetch),
    getCachedStatistics(fetch),
  ]);

  const lastPage = searchResult.ok ? searchResult.data.totalPages : 0;
  if (lastPage > 0 && searchRequest.page > lastPage) {
    redirect(307, `?${buildContractSearchParams({ ...searchRequest, page: lastPage })}`);
  }

  return { searchRequest, searchResult, statisticsResponse };
};
