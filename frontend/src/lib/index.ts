import {
  type CpvList,
  type EntityName,
  type GetContractResponse,
  type GetEntityResponse,
  type LocationNode,
  type SearchContractsRequest,
  type SearchEntitiesRequest,
  type SearchedContract,
  type SearchedEntity,
  type SearchResponse,
  type Statistics,
} from "$lib/types/api";

export type ApiResult<T> = { ok: true; data: T } | { ok: false; status: number; message: string };

async function apiFetch<T>(
  fetchFn: typeof fetch,
  input: string,
  init?: RequestInit,
): Promise<ApiResult<T>> {
  try {
    const response = await fetchFn(input, {
      headers: { "Content-Type": "application/json" },
      ...init,
    });

    if (!response.ok || response.status !== 200) {
      const errorData = await response.json().catch(() => ({ message: "Erro desconhecido" }));
      return {
        ok: false,
        status: response.status,
        message: errorData.message || `Error ${response.status}: ${response.statusText}`,
      };
    }

    return { ok: true, data: await response.json() };
  } catch (e) {
    return { ok: false, status: 0, message: e instanceof Error ? e.message : "Erro desconhecido" };
  }
}

export const MAX_QUERY_LENGTH = 512;
export const MAX_ENTITY_FILTER_LENGTH = 256;
export const MAX_ENTITY_FILTERS = 20;
export const MAX_CPV_FILTERS = 50;
export const MAX_LOCATION_FILTERS = 50;

const RECENT_FEATURE_DAYS = 30;

export function isRecentFeature(featureAddedDate: string) {
  return Date.now() < Date.parse(featureAddedDate) + RECENT_FEATURE_DAYS * 24 * 60 * 60 * 1000;
}

export function searchContracts(
  data: SearchContractsRequest,
  fetchFn = fetch,
): Promise<ApiResult<SearchResponse<SearchedContract>>> {
  return apiFetch(fetchFn, "/api/contract/search", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export function searchEntities(
  data: SearchEntitiesRequest,
  fetchFn = fetch,
): Promise<ApiResult<SearchResponse<SearchedEntity>>> {
  return apiFetch(fetchFn, "/api/entity/search", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export function getContract(id: number, fetchFn = fetch): Promise<ApiResult<GetContractResponse>> {
  return apiFetch(fetchFn, `/api/contract/${id}`);
}

export function getEntity(id: string, fetchFn = fetch): Promise<ApiResult<GetEntityResponse>> {
  return apiFetch(fetchFn, `/api/entity/${encodeURIComponent(id)}`);
}

export function fetchEntityNames(ids: string[], fetchFn = fetch): Promise<ApiResult<EntityName[]>> {
  const params = new URLSearchParams(ids.map((id) => ["ids", id]));
  return apiFetch(fetchFn, `/api/entity/names?${params}`);
}

export function fetchStatistics(fetchFn = fetch): Promise<ApiResult<Statistics>> {
  return apiFetch(fetchFn, `/api/statistics`);
}

export function fetchCpvs(fetchFn = fetch): Promise<ApiResult<CpvList>> {
  return apiFetch(fetchFn, `/api/cpvs`);
}

export function fetchLocations(fetchFn = fetch): Promise<ApiResult<LocationNode[]>> {
  return apiFetch(fetchFn, `/api/locations`);
}

export function getBaseGovContractUrl(contractId: number) {
  return `https://www.base.gov.pt/Base4/pt/detalhe/?type=contratos&id=${contractId}`;
}

export function getBaseGovEntityUrl(entityId: number) {
  return `https://www.base.gov.pt/Base4/pt/detalhe/?type=entidades&id=${entityId}`;
}

export function getBaseGovAnnouncementUrl(announcementId: number) {
  return `https://www.base.gov.pt/Base4/pt/detalhe/?type=anuncios&id=${announcementId}`;
}

export function getBaseGovDocumentUrl(documentId: number) {
  return `https://www.base.gov.pt/Base4/pt/resultados/?type=doc_documentos&id=${documentId}`;
}
