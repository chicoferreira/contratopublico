import {
  Sort,
  type Filters,
  type SearchContractsRequest,
  type SearchEntitiesRequest,
} from "$lib/types/api";
import { MAX_CPV_FILTERS, MAX_LOCATION_FILTERS } from "$lib";
import { validateEnumOrDefault } from "$lib/utils";
import { CONTRACT_TYPES } from "$lib/contract-types";
import { PROCEDURE_TYPES } from "$lib/procedure-types";

type ParamValue = string | number | string[] | undefined;

const DEFAULT_PAGE = 1;

const DEFAULT_CONTRACT_SORT: Sort.SortBy<Sort.ContractField> = {
  field: "publicationDate",
  direction: "descending",
};

const DEFAULT_ENTITY_SORT: Sort.SortBy<Sort.EntityField> = {
  field: "totalAmount",
  direction: "descending",
};

export function parseEntitySearchParams(params: URLSearchParams): Required<SearchEntitiesRequest> {
  return {
    query: params.get("query") ?? "",
    sort: parseSort(params, Sort.entityFields, DEFAULT_ENTITY_SORT),
    page: parsePage(params.get("page")),
  };
}

export function buildEntitySearchParams({ query, sort, page }: Required<SearchEntitiesRequest>) {
  return toSearchParams(
    { query, page, sortField: sort.field, sortDirection: sort.direction },
    {
      page: DEFAULT_PAGE,
      sortField: DEFAULT_ENTITY_SORT.field,
      sortDirection: DEFAULT_ENTITY_SORT.direction,
    },
  );
}

export function parseContractSearchParams(
  params: URLSearchParams,
): Required<SearchContractsRequest> {
  return {
    query: params.get("query") ?? "",
    sort: parseSort(params, Sort.contractFields, DEFAULT_CONTRACT_SORT),
    filters: parseContractFilters(params),
    page: parsePage(params.get("page")),
  };
}

export function buildContractSearchParams({
  query,
  sort,
  filters,
  page,
}: Required<SearchContractsRequest>) {
  return toSearchParams(
    { query, page, sortField: sort.field, sortDirection: sort.direction, ...filters },
    {
      page: DEFAULT_PAGE,
      sortField: DEFAULT_CONTRACT_SORT.field,
      sortDirection: DEFAULT_CONTRACT_SORT.direction,
    },
  );
}

export function buildContractSearchUrl(filters: Filters, sort = DEFAULT_CONTRACT_SORT) {
  return `/?${buildContractSearchParams({ query: "", sort, filters, page: DEFAULT_PAGE })}`;
}

function toSearchParams(values: Record<string, ParamValue>, defaults: Record<string, ParamValue>) {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(values)) {
    const text = value === undefined ? "" : String(value);
    if (text && value !== defaults[key]) params.set(key, text);
  }
  return params;
}

function parseContractFilters(params: URLSearchParams): Filters {
  const filters: Filters = {};

  const parse = <K extends keyof Filters>(
    key: K,
    parser: (value: string) => Filters[K] | undefined,
  ) => {
    const value = params.get(key);
    const parsed = value ? parser(value) : undefined;
    if (parsed !== undefined) filters[key] = parsed;
  };

  parse("minId", parseInteger);
  parse("maxId", parseInteger);
  parse("contracted", String);
  parse("contracting", String);
  parse("startPublicationDate", String);
  parse("endPublicationDate", String);
  parse("startSigningDate", String);
  parse("endSigningDate", String);
  parse("minPrice", parseInteger);
  parse("maxPrice", parseInteger);
  parse("contractTypes", (value) => parseKnownValues(value, CONTRACT_TYPES));
  parse("procedureTypes", (value) => parseKnownValues(value, PROCEDURE_TYPES));
  parse("cpvs", (value) => value.split(",").slice(0, MAX_CPV_FILTERS));
  parse("locations", (value) => value.split(",").slice(0, MAX_LOCATION_FILTERS));

  return filters;
}

function parseSort<F extends string>(
  params: URLSearchParams,
  fields: readonly F[],
  defaultSort: Sort.SortBy<F>,
): Sort.SortBy<F> {
  return {
    field: validateEnumOrDefault(params.get("sortField"), fields, defaultSort.field),
    direction: validateEnumOrDefault(
      params.get("sortDirection"),
      Sort.directions,
      defaultSort.direction,
    ),
  };
}

function parsePage(value: string | null) {
  const page = value ? parseInteger(value) : undefined;
  return page !== undefined && page > DEFAULT_PAGE ? page : DEFAULT_PAGE;
}

function parseInteger(value: string) {
  const number = Number(value);
  return Number.isSafeInteger(number) ? number : undefined;
}

function parseKnownValues<T extends string>(value: string, options: Record<T, unknown>) {
  const selected = value.split(",");
  const known = (Object.keys(options) as T[]).filter((option) => selected.includes(option));
  return known.length ? known : undefined;
}
