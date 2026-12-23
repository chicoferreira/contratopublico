import { parseDate } from "@internationalized/date";
import {
  Sort,
  type Filters,
  type SearchContractsRequest,
  type SearchEntitiesRequest,
} from "$lib/types/api";
import { MAX_CPV_FILTERS, MAX_ENTITY_FILTERS, MAX_LOCATION_FILTERS } from "$lib";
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
    if (value === undefined || value === "" || value === defaults[key]) continue;
    for (const item of [value].flat()) params.append(key, String(item));
  }
  return params;
}

function parseContractFilters(params: URLSearchParams): Filters {
  const filters: Filters = {};

  const parseList = <K extends keyof Filters>(
    key: K,
    parser: (values: string[]) => Filters[K] | undefined,
  ) => {
    const values = [...new Set(params.getAll(key))].filter(Boolean);
    const parsed = values.length ? parser(values) : undefined;
    if (parsed !== undefined) filters[key] = parsed;
  };

  const parse = <K extends keyof Filters>(
    key: K,
    parser: (value: string) => Filters[K] | undefined,
  ) => parseList(key, ([value]) => parser(value));

  parse("minId", parseId);
  parse("maxId", parseId);
  parseList("contracted", (values) => values.slice(0, MAX_ENTITY_FILTERS));
  parseList("contracting", (values) => values.slice(0, MAX_ENTITY_FILTERS));
  parse("startPublicationDate", parseDateString);
  parse("endPublicationDate", parseDateString);
  parse("startSigningDate", parseDateString);
  parse("endSigningDate", parseDateString);
  parse("minPrice", parseInteger);
  parse("maxPrice", parseInteger);
  parseList("contractTypes", (values) => parseKnownValues(values, CONTRACT_TYPES));
  parseList("procedureTypes", (values) => parseKnownValues(values, PROCEDURE_TYPES));
  parseList("cpvs", (values) => splitCodes(values).slice(0, MAX_CPV_FILTERS));
  parseList("locations", (values) => splitCodes(values).slice(0, MAX_LOCATION_FILTERS));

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

function parseId(value: string) {
  const id = parseInteger(value);
  return id !== undefined && id >= 0 ? id : undefined;
}

function parseDateString(value: string) {
  try {
    return parseDate(value).toString();
  } catch {
    return undefined;
  }
}

function splitCodes(values: string[]) {
  return [...new Set(values.flatMap((value) => value.split(",")))];
}

function parseKnownValues<T extends string>(values: string[], options: Record<T, unknown>) {
  const selected = splitCodes(values);
  const known = (Object.keys(options) as T[]).filter((option) => selected.includes(option));
  return known.length ? known : undefined;
}
