export interface Contract {
  id: number;
  description: string | null;
  objectBriefDescription: string;
  procedureType: ProcedureType | null;
  contracting: Entity[];
  contracted: Entity[];
  cpvs: ContractCpv[];
  publicationDate: string;
  signingDate: string | null;
  initialContractualPrice: number;
  regime: string | null;
  contractStatus: string | null;
  nonWrittenContractJustificationTypes: string[];
  contractTypes: ContractType[];
  executionDeadlineDays: number;
  executionPlaces: DetailedExecutionPlace[];
  contractFundamentationType: string;
  contestants: Entity[];
  invitees: Entity[];
  documents: Document[] | null;
  contractingProcedureUrl: string | null;
  announcementId: number | null;
  directAwardFundamentationType: string | null;
  observations: string | null;
  endOfContractType: string | null;
  closeDate: string | null;
  totalEffectivePrice: number | null;
  causesDeadlineChange: string | null;
  causesPriceChange: string | null;
  estimatedBasePrice: number | null;
  awardDecisionDate: string | null;
  frameworkAgreementDescription: string | null;
  specialMeasures: string | null;
  ambientCriteria: boolean;
}

export type ProcedureType =
  | "directAward"
  | "directAwardRuralFires"
  | "simplifiedDirectAward"
  | "simplifiedDirectAwardSpecialMeasures"
  | "priorConsultation"
  | "priorConsultationRuralFires"
  | "simplifiedPriorConsultation"
  | "publicTender"
  | "simplifiedPublicTender"
  | "restrictedTender"
  | "simplifiedRestrictedTender"
  | "negotiatedProcedure"
  | "competitiveDialogue"
  | "innovationPartnership"
  | "frameworkAgreementArt258"
  | "frameworkAgreementArt259"
  | "goodsProvision"
  | "socialAndOtherSpecificServices"
  | "simplifiedDesignContest"
  | "simplifiedIdeasContest"
  | "specialSectorsExemption"
  | "excludedContracting";

export type ContractType =
  | "goodsAcquisition"
  | "servicesAcquisition"
  | "publicWorksConcession"
  | "publicServicesConcession"
  | "publicWorks"
  | "goodsLease"
  | "partnership"
  | "other";

export type EntityType =
  | "body-pl"
  | "body-pl-cga"
  | "body-pl-la"
  | "body-pl-ra"
  | "cga"
  | "def-cont"
  | "eu-ins-bod-ag"
  | "int-org"
  | "la"
  | "org-sub"
  | "org-sub-cga"
  | "org-sub-la"
  | "org-sub-ra"
  | "pub-undert"
  | "pub-undert-cga"
  | "pub-undert-la"
  | "pub-undert-ra"
  | "ra"
  | "spec-rights-entity";

export type EntityActivity =
  | "airport"
  | "defence"
  | "econ-aff"
  | "education"
  | "electricity"
  | "env-pro"
  | "gas-heat"
  | "gas-oil"
  | "gen-pub"
  | "hc-am"
  | "health"
  | "port"
  | "post"
  | "pub-os"
  | "rail"
  | "rcr"
  | "soc-pro"
  | "solid-fuel"
  | "urttb"
  | "water";

export interface Entity {
  id: string | null;
  nif: string | null;
  description: string;
}

export type CpvList = Record<string, string>;

export interface DetailedExecutionPlace {
  country: ExecutionPlacePart;
  region: ExecutionPlacePart | null;
  municipality: ExecutionPlacePart | null;
}

export interface ExecutionPlacePart {
  id: string;
  label: string;
}

export interface LocationNode {
  id: string;
  label: string;
  children: LocationNode[];
}

export interface Cpv {
  code: string;
  designation: string;
}

export interface ContractCpv extends Cpv {
  value: number | null;
  main: boolean;
}

export interface Document {
  id: number;
  description: string;
}

export interface SearchContractsRequest {
  query: string;
  sort?: Sort.SortBy<Sort.ContractField>;
  filters?: Filters;
  page?: number;
}

export interface SearchResponse<T> {
  hits: T[];
  total: number;
  page: number;
  totalPages: number;
  elapsedMillis: number;
  hitsPerPage: number;
}

export interface SearchableContract {
  id: number;
  procedureType: ProcedureType | null;
  procedureTypeTitle: string | null;
  procedureTypeSubtitle: string | null;
  publicationDate: string;
  signingDate: string | null;
  objectBriefDescription: string;
  initialContractualPrice: number;
  contracting: Entity[];
  contracted: Entity[];
  cpvs: ContractCpv[];
  contractTypes: ContractType[];
  contractTypeLabels: string[];
  executionPlaces: DetailedExecutionPlace[];
  contestants: Entity[];
  invitees: Entity[];
  documents: Document[];
  contractingProcedureUrl: string | null;
  announcementId: number | null;
}

export type SearchedContract = SearchableContract & MatchingRanges;

export interface SearchEntitiesRequest {
  query: string;
  sort?: Sort.SortBy<Sort.EntityField>;
  page?: number;
}

export interface SearchableEntity {
  id: string;
  name: string;
  otherNames: string[];
  nif: string | null;
  location: string | null;
  entityType: EntityType | null;
  entityTypeLabel: string | null;
  activity: EntityActivity | null;
  activityLabel: string | null;
  sme: boolean | null;
  contracting: EntityStatistic | null;
  contracted: EntityStatistic | null;
  total: EntityStatistic;
}

export type SearchedEntity = SearchableEntity & MatchingRanges;

export interface EntityName {
  id: string;
  name: string;
  nif: string | null;
}

export type GetContractResponse = Contract | null;

export namespace Sort {
  export interface SortBy<F extends string> {
    field: F;
    direction: Direction;
  }

  export const contractFields = ["id", "publicationDate", "signingDate", "price"] as const;
  export type ContractField = (typeof contractFields)[number];

  export const entityFields = [
    "id",
    "totalAmount",
    "totalCount",
    "contractingAmount",
    "contractingCount",
    "contractedAmount",
    "contractedCount",
  ] as const;
  export type EntityField = (typeof entityFields)[number];

  export const directions = ["ascending", "descending"] as const;
  export type Direction = (typeof directions)[number];
}

export interface Filters {
  minId?: number;
  maxId?: number;
  startPublicationDate?: string;
  endPublicationDate?: string;
  startSigningDate?: string;
  endSigningDate?: string;
  contracted?: string[];
  contracting?: string[];
  minPrice?: number;
  maxPrice?: number;
  contractTypes?: ContractType[];
  procedureTypes?: ProcedureType[];
  cpvs?: string[];
  locations?: string[];
}

export interface MatchingRanges {
  matchingRanges: {
    [key: string]: MatchingRange[];
  };
}

export interface MatchingRange {
  start: number;
  end: number;
  indices?: number[];
}

export interface EntityResponse {
  name: string;
  nif: string | null;
  location: string | null;
  entityType: EntityType | null;
  activity: EntityActivity | null;
  sme: boolean | null;
  foundNames: EntityFoundNameEntry[];
  foundPortalIds: EntityFoundPortalIdEntry[];
  contracting: EntityRoleStatistics | null;
  contracted: EntityRoleStatistics | null;
}

export type GetEntityResponse = EntityResponse | null;

export interface EntityFoundNameEntry {
  name: string;
  count: number;
}

export interface EntityFoundPortalIdEntry {
  id: number;
  count: number;
}

export type EntityRole = "contracting" | "contracted";

export interface EntityRoleStatistics {
  daily: EntityDailyStatistic[];
  contractTypes: (EntityStatistic & { type: ContractType })[];
  procedureTypes: (EntityStatistic & { type: ProcedureType | null })[];
  biggestContracts: EntityContract[];
  recentContracts: EntityContract[];
  counterpartyTotal: EntityCounterpartyTotal;
  biggestCounterparties: EntityCounterpartyStatistic[];
  frequentCounterparties: EntityCounterpartyStatistic[];
  amountRank: number | null;
}

export interface EntityCounterpartyTotal extends EntityStatistic {
  entities: number;
}

export interface EntityCounterpartyStatistic extends EntityStatistic {
  id: string;
  nif: string | null;
  name: string;
  location: string | null;
  entityType: EntityType | null;
  activity: EntityActivity | null;
  sme: boolean | null;
}

export interface EntityContract {
  id: number;
  objectBriefDescription: string;
  initialContractualPrice: number;
  publicationDate: string;
  procedureType: ProcedureType | null;
  contractTypes: ContractType[];
  counterparties: EntityCounterparty[];
}

export interface EntityCounterparty {
  id: string | null;
  name: string;
}

export interface EntityStatistic {
  count: number;
  amount: number;
}

export interface EntityDailyStatistic extends EntityStatistic {
  date: string;
}

export interface Statistics {
  totalSpentLast365Days: number;
  contractsLast365Days: number;
  totalSpentLast30Days: number;
  contractsLast30Days: number;
  totalSpentLast7Days: number;
  contractsLast7Days: number;
}
