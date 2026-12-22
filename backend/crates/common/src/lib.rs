use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use sqlx::Type;

use cpv::CpvCode;
use db::ContractRole;
use eforms::{EntityActivity, EntityType};
use location::{Country, ExecutionPlace, Municipality, Region};

pub mod cpv;
pub mod db;
pub mod eforms;
pub mod location;
pub mod searchdb;

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contract {
    pub id: u64,
    pub procedure_type: Option<ProcedureType>,
    pub publication_date: Date,
    pub signing_date: Option<Date>,
    pub object_brief_description: String,
    pub initial_contractual_price: Currency,
    pub description: Option<String>,
    pub contracting: Vec<Entity>,
    pub contracted: Vec<Entity>,
    pub cpvs: Vec<ContractCpv>,
    pub regime: Option<String>,
    pub contract_status: Option<String>,
    pub non_written_contract_justification_types: Vec<String>,
    pub contract_types: Vec<ContractType>,
    pub execution_deadline_days: usize,
    pub execution_places: Vec<ExecutionPlace>,
    pub contract_fundamentation_type: String,
    pub contestants: Vec<Entity>,
    pub invitees: Vec<Entity>,
    pub documents: Option<Vec<Document>>,
    pub contracting_procedure_url: Option<String>,
    pub announcement_id: Option<usize>,
    pub direct_award_fundamentation_type: Option<String>,
    pub observations: Option<String>,
    pub end_of_contract_type: Option<String>,
    pub close_date: Option<Date>,
    pub total_effective_price: Option<Currency>,
    pub causes_deadline_change: Option<String>,
    pub causes_price_change: Option<String>,
    pub estimated_base_price: Option<Currency>,
    pub award_decision_date: Option<Date>,
    pub framework_agreement_description: Option<String>,
    pub special_measures: Option<String>,
    pub ambient_criteria: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[serde(rename_all = "camelCase")]
#[sqlx(type_name = "contract_type", rename_all = "camelCase")]
pub enum ContractType {
    GoodsAcquisition,
    ServicesAcquisition,
    PublicWorksConcession,
    PublicServicesConcession,
    PublicWorks,
    GoodsLease,
    Partnership,
    Other,
}

impl ContractType {
    pub fn label(self) -> &'static str {
        match self {
            ContractType::GoodsAcquisition => "Aquisição de Bens Móveis",
            ContractType::ServicesAcquisition => "Aquisição de Serviços",
            ContractType::PublicWorksConcession => "Concessão de Obras Públicas",
            ContractType::PublicServicesConcession => "Concessão de Serviços Públicos",
            ContractType::PublicWorks => "Empreitadas de Obras Públicas",
            ContractType::GoodsLease => "Locação de Bens Móveis",
            ContractType::Partnership => "Sociedade",
            ContractType::Other => "Outros",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "camelCase")]
#[sqlx(type_name = "procedure_type", rename_all = "camelCase")]
pub enum ProcedureType {
    DirectAward,
    DirectAwardRuralFires,
    SimplifiedDirectAward,
    SimplifiedDirectAwardSpecialMeasures,
    PriorConsultation,
    PriorConsultationRuralFires,
    SimplifiedPriorConsultation,
    PublicTender,
    SimplifiedPublicTender,
    RestrictedTender,
    SimplifiedRestrictedTender,
    NegotiatedProcedure,
    CompetitiveDialogue,
    InnovationPartnership,
    FrameworkAgreementArt258,
    FrameworkAgreementArt259,
    GoodsProvision,
    SocialAndOtherSpecificServices,
    SimplifiedDesignContest,
    SimplifiedIdeasContest,
    SpecialSectorsExemption,
    ExcludedContracting,
}

impl ProcedureType {
    pub fn title_and_subtitle(self) -> (&'static str, Option<&'static str>) {
        use ProcedureType::*;
        match self {
            DirectAward => ("Ajuste Direto", None),
            DirectAwardRuralFires => ("Ajuste Direto", Some("Fogos Rurais")),
            SimplifiedDirectAward => ("Ajuste Direto", Some("Simplificado")),
            SimplifiedDirectAwardSpecialMeasures => {
                ("Ajuste Direto", Some("Simplificado Especial"))
            }
            PriorConsultation => ("Consulta Prévia", None),
            PriorConsultationRuralFires => ("Consulta Prévia", Some("Fogos Rurais")),
            SimplifiedPriorConsultation => ("Consulta Prévia", Some("Simplificada")),
            PublicTender => ("Concurso Público", None),
            SimplifiedPublicTender => ("Concurso Público", Some("Simplificado")),
            RestrictedTender => ("Concurso Limitado por Prévia Qualificação", None),
            SimplifiedRestrictedTender => (
                "Concurso Limitado por Prévia Qualificação",
                Some("Simplificado"),
            ),
            NegotiatedProcedure => ("Procedimento de Negociação", None),
            CompetitiveDialogue => ("Diálogo Concorrencial", None),
            InnovationPartnership => ("Parceria para a Inovação", None),
            FrameworkAgreementArt258 => ("Acordo-Quadro", Some("Sem Nova Concorrência")),
            FrameworkAgreementArt259 => ("Acordo-Quadro", Some("Com Nova Concorrência")),
            GoodsProvision => ("Disponibilização de Bens Móveis", None),
            SocialAndOtherSpecificServices => {
                ("Serviços Sociais e Outros Serviços Específicos", None)
            }
            SimplifiedDesignContest => ("Concurso de Conceção", Some("Simplificado")),
            SimplifiedIdeasContest => ("Concurso de Ideias", Some("Simplificado")),
            SpecialSectorsExemption => ("Setores Especiais", Some("Isenção")),
            ExcludedContracting => ("Contratação Excluída", None),
        }
    }
}

/// A CPV entry of a contract. The same code can appear in several entries, each with its own value.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct ContractCpv {
    pub code: CpvCode,
    /// `None` when the source doesn't give one.
    pub value: Option<Currency>,
    /// Whether it's the main CPV. Contracts normally have one, but some have none or several.
    pub main: bool,
}

/// A CPV entry of a contract, with its designation.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct DetailedCpv {
    pub code: String,
    pub designation: String,
    pub value: Option<Currency>,
    pub main: bool,
}

impl From<ContractCpv> for DetailedCpv {
    fn from(cpv: ContractCpv) -> Self {
        DetailedCpv {
            code: cpv.code.inner().to_string(),
            designation: cpv.code.designation().to_string(),
            value: cpv.value,
            main: cpv.main,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Type)]
#[sqlx(type_name = "contract_source", rename_all = "snake_case")]
pub enum ContractSource {
    BasePortal,
    BaseApi,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct Entity {
    pub id: Option<String>,
    pub nif: Option<String>,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct ContractEntity {
    pub contract_id: u64,
    pub role: ContractRole,
    pub entity: Entity,
    pub portal_id: Option<u64>,
    pub source: ContractSource,
    pub location: Option<String>,
    pub entity_type: Option<EntityType>,
    pub activity: Option<EntityActivity>,
    pub sme: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct Document {
    pub id: u64,
    pub description: String,
}

/// A currency value that is represented as a `isize`.
/// The last two digits always represent cents.
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Default)]
pub struct Currency(pub isize);

/// An execution place with every level filled in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetailedExecutionPlace {
    pub country: ExecutionPlacePart<Country>,
    pub region: Option<ExecutionPlacePart<Region>>,
    pub municipality: Option<ExecutionPlacePart<Municipality>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionPlacePart<T> {
    pub id: T,
    pub label: String,
}

impl From<ExecutionPlace> for DetailedExecutionPlace {
    fn from(place: ExecutionPlace) -> Self {
        let (country, region, municipality) = match place {
            ExecutionPlace::Country(country) => (country, None, None),
            ExecutionPlace::Region(region) => (region.country(), Some(region), None),
            ExecutionPlace::Municipality(municipality) => {
                let region = municipality.region();
                (region.country(), Some(region), Some(municipality))
            }
        };

        DetailedExecutionPlace {
            country: ExecutionPlacePart {
                id: country,
                label: country.label().to_string(),
            },
            region: region.map(|region| ExecutionPlacePart {
                id: region,
                label: region.label().to_string(),
            }),
            municipality: municipality.map(|municipality| ExecutionPlacePart {
                id: municipality,
                label: municipality.label().to_string(),
            }),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchableEntity {
    pub id: String,
    pub name: String,
    pub other_names: Vec<String>,
    pub nif: Option<String>,
    pub location: Option<String>,
    pub entity_type: Option<EntityType>,
    pub entity_type_label: Option<String>,
    pub activity: Option<EntityActivity>,
    pub activity_label: Option<String>,
    pub sme: Option<bool>,
    pub contracting: Option<EntityStatistic>,
    pub contracted: Option<EntityStatistic>,
    pub total: EntityStatistic,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct EntityStatistic {
    pub count: i64,
    pub amount: Currency,
}

/// The contract struct that will be saved in meilisearch
/// with only important parameters for faster search
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchableContract {
    pub id: u64,
    pub procedure_type: Option<ProcedureType>,
    // The title and subtitle are stored as strings so they are still searchable
    pub procedure_type_title: Option<String>,
    pub procedure_type_subtitle: Option<String>,
    pub publication_date: Date,
    pub signing_date: Option<Date>,
    pub object_brief_description: String,
    pub initial_contractual_price: Currency,
    pub contracting: Vec<Entity>,
    pub contracted: Vec<Entity>,
    pub cpvs: Vec<DetailedCpv>,
    pub contract_types: Vec<ContractType>,
    // The labels are stored as strings so they are still searchable
    pub contract_type_labels: Vec<String>,
    pub execution_places: Vec<DetailedExecutionPlace>,
    pub contestants: Vec<Entity>,
    pub invitees: Vec<Entity>,
    pub documents: Vec<Document>,
    pub contracting_procedure_url: Option<String>,
    pub announcement_id: Option<usize>,
}

impl From<Contract> for SearchableContract {
    fn from(contract: Contract) -> Self {
        let (title, subtitle) = contract
            .procedure_type
            .map(ProcedureType::title_and_subtitle)
            .unzip();

        SearchableContract {
            id: contract.id,
            procedure_type: contract.procedure_type,
            procedure_type_title: title.map(str::to_string),
            procedure_type_subtitle: subtitle.flatten().map(str::to_string),
            publication_date: contract.publication_date,
            signing_date: contract.signing_date,
            object_brief_description: contract.object_brief_description,
            initial_contractual_price: contract.initial_contractual_price,
            contracting: contract.contracting,
            contracted: contract.contracted,
            cpvs: contract.cpvs.into_iter().map(DetailedCpv::from).collect(),
            contract_type_labels: contract
                .contract_types
                .iter()
                .map(|contract_type| contract_type.label().to_string())
                .collect(),
            contract_types: contract.contract_types,
            execution_places: contract
                .execution_places
                .into_iter()
                .map(DetailedExecutionPlace::from)
                .collect(),
            contestants: contract.contestants,
            invitees: contract.invitees,
            documents: contract.documents.unwrap_or_default(),
            contracting_procedure_url: contract.contracting_procedure_url,
            announcement_id: contract.announcement_id,
        }
    }
}
