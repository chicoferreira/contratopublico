use std::collections::HashSet;

use anyhow::Context;
use common::{
    Contract, ContractCpv, ContractEntity, ContractSource, ContractType, Currency, Document,
    Entity, ProcedureType,
    cpv::CpvCode,
    db::ContractRole,
    eforms::{EntityActivity, EntityType},
    location::{Country, ExecutionPlace, Municipality, Region},
};
use itertools::{Itertools, izip};
use jiff::civil::Date;
use reqwest::Url;

use crate::sources::{
    base_api::{BaseApiContract, BaseApiCpv, BaseApiInvitee},
    base_portal::{BasePortalContract, BasePortalDocument, BasePortalEntity},
    text::Text,
};

const DIRECT_AWARD_NOT_APPLICABLE: &str = "Não aplicável";
const FRAMEWORK_AGREEMENT_NOT_APPLICABLE: &str = "Não aplicável.";
const CPV_VALUE_UNSET: &str = "Inexistente";
const EXECUTION_PLACE_PLACEHOLDERS: [&str; 3] = [
    "Todos",
    "Distrito não determinado",
    "Concelho não determinado",
];

pub struct JoinedContract {
    pub contract: Contract,
    pub entities: Vec<ContractEntity>,
}

pub fn join_contract(sources: Sources) -> anyhow::Result<JoinedContract> {
    if let Some(api) = sources.get_api().filter(|api| !api.unknown.is_empty()) {
        let id = api.id;
        let fields = api.unknown.keys().collect_vec();
        log::warn!("BASE API contract {id} has unknown fields: {fields:?}");
    }

    let contracting = join_entities(&sources, ContractRole::Contracting)?;
    let contracted = join_entities(&sources, ContractRole::Contracted)?;

    let mut contract = Contract {
        id: sources.api_first(|c| c.id, |c| c.id),
        procedure_type: sources.try_api_first(
            |c| parse_procedure_type(&c.procedure_type),
            |c| parse_procedure_type(&c.contracting_procedure_type),
        )?,
        publication_date: sources.try_api_first(
            |c| parse_api_date(&c.publication_date),
            |c| parse_portal_date(&c.publication_date),
        )?,
        signing_date: sources.try_api_first_option(
            |c| parse_optional_api_date(&c.signing_date),
            |c| c.signing_date.as_deref().map(parse_portal_date).transpose(),
        )?,
        object_brief_description: sources.api_first(
            |c| c.object_brief_description.to_string(),
            |c| c.object_brief_description.to_string(),
        ),
        initial_contractual_price: sources.try_api_first(
            |c| Ok(euros_to_currency(c.initial_contractual_price)),
            |c| parse_portal_euros(&c.initial_contractual_price),
        )?,
        description: sources.api_first_option(
            |c| c.description.non_empty(),
            |c| c.description.as_deref().map(String::from),
        ),
        contracting: contracting.iter().map(|e| e.entity.clone()).collect(),
        contracted: contracted.iter().map(|e| e.entity.clone()).collect(),
        cpvs: sources.try_api_first(
            |c| api_cpvs(&c.cpvs),
            |c| parse_portal_cpvs(&c.cpvs, &c.cpvs_value, &c.cpvs_type),
        )?,
        regime: sources.api_first_option(
            |c| c.regime.non_empty(),
            |c| c.regime.as_deref().map(String::from),
        ),
        contract_status: sources.api_first_option(
            |c| c.contract_status.non_empty(),
            |c| c.contract_status.as_deref().map(String::from),
        ),
        non_written_contract_justification_types: sources.portal_first(
            |c| parse_portal_list(&c.non_written_contract_justification_types, "<br/>"),
            |c| api_list(&c.non_written_contract_justification_types),
        ),
        contract_types: sources.try_api_first(
            |c| parse_contract_types(api_list(&c.contract_types)),
            |c| parse_contract_types(parse_portal_list(&c.contract_types, "<br/>")),
        )?,
        execution_deadline_days: sources.try_api_first(
            |c| parse_api_execution_deadline(c.execution_deadline_days),
            |c| parse_portal_execution_deadline(&c.execution_deadline),
        )?,
        execution_places: sources.try_api_first(
            |c| parse_execution_places(api_list(&c.execution_places)),
            |c| parse_execution_places(parse_portal_list(&c.execution_place, "<BR/>")),
        )?,
        contract_fundamentation_type: sources.api_first(
            |c| c.contract_fundamentation_type.to_string(),
            |c| c.contract_fundamentation_type.to_string(),
        ),
        contestants: sources.portal_first(
            |c| portal_entities(&c.contestants),
            |c| api_contestants(&c.contestants),
        ),
        invitees: sources.portal_first(
            |c| portal_entities(&c.invitees),
            |c| api_invitees(&c.invitees),
        ),
        documents: sources.get_portal().map(|c| portal_documents(&c.documents)),
        contracting_procedure_url: sources.api_first_option(
            |c| parse_procedure_url(&c.contracting_procedure_url),
            |c| {
                c.contracting_procedure_url
                    .as_deref()
                    .and_then(parse_procedure_url)
            },
        ),
        announcement_id: sources.try_api_first_option(
            |c| parse_optional_api_id(&c.announcement_id),
            |c| Ok(usize::try_from(c.announcement_id).ok()),
        )?,
        direct_award_fundamentation_type: sources.portal_first_option(
            |c| {
                Some(c.direct_award_fundamentation_type.to_string())
                    .filter(|value| value != DIRECT_AWARD_NOT_APPLICABLE)
            },
            |c| c.direct_award_fundamentation_type.non_empty(),
        ),
        observations: sources.api_first_option(
            |c| c.observations.non_empty(),
            |c| c.observations.as_deref().map(String::from),
        ),
        end_of_contract_type: sources.portal_first_option(
            |c| c.end_of_contract_type.as_deref().map(String::from),
            |c| c.end_of_contract_type.non_empty(),
        ),
        close_date: sources.try_api_first_option(
            |c| parse_optional_api_date(&c.close_date),
            |c| c.close_date.as_deref().map(parse_portal_date).transpose(),
        )?,
        total_effective_price: sources.try_api_first_option(
            |c| Ok(optional_currency(c.total_effective_price)),
            |c| {
                c.total_effective_price
                    .as_deref()
                    .map(parse_portal_euros)
                    .transpose()
            },
        )?,
        causes_deadline_change: sources.api_first_option(
            |c| c.causes_deadline_change.non_empty(),
            |c| c.causes_deadline_change.as_deref().map(String::from),
        ),
        causes_price_change: sources.api_first_option(
            |c| c.causes_price_change.non_empty(),
            |c| c.causes_price_change.as_deref().map(String::from),
        ),
        estimated_base_price: sources.try_api_first_option(
            |c| {
                Ok((c.estimated_base_price > 0.0)
                    .then(|| euros_to_currency(c.estimated_base_price)))
            },
            |c| {
                Ok(c.estimated_base_price
                    .as_deref()
                    .map(parse_portal_euros)
                    .transpose()?
                    .filter(|price| price.0 > 0))
            },
        )?,
        award_decision_date: sources.try_api_first_option(
            |c| parse_optional_api_date(&c.award_decision_date),
            |_| Ok(None),
        )?,
        framework_agreement_description: sources.api_first_option(
            |c| c.framework_agreement_description.non_empty(),
            |c| {
                c.framework_agreement_procedure_description
                    .non_empty()
                    .filter(|description| description != FRAMEWORK_AGREEMENT_NOT_APPLICABLE)
            },
        ),
        special_measures: sources.api_first_option(
            |c| c.special_measures.non_empty(),
            |c| c.special_measures.as_ref().and_then(Text::non_empty),
        ),
        ambient_criteria: sources
            .api_first(|c| &c.ambient_criteria == "Sim", |c| c.ambient_criteria),
    };

    // BASE sends the contract date of simplified direct awards as the close date
    use ProcedureType::{SimplifiedDirectAward, SimplifiedDirectAwardSpecialMeasures};
    if let Some(SimplifiedDirectAward | SimplifiedDirectAwardSpecialMeasures) =
        contract.procedure_type
    {
        contract.signing_date = contract.signing_date.or(contract.close_date.take());
    }

    Ok(JoinedContract {
        contract,
        entities: [contracting, contracted].concat(),
    })
}

pub enum Sources<'a> {
    Api(&'a BaseApiContract),
    Portal(&'a BasePortalContract),
    Both(&'a BaseApiContract, &'a BasePortalContract),
}

impl<'a> Sources<'a> {
    /// Returns `None` if neither source has the contract.
    pub fn new(
        api: &'a Option<BaseApiContract>,
        portal: &'a Option<BasePortalContract>,
    ) -> Option<Self> {
        match (api, portal) {
            (Some(api), Some(portal)) => Some(Self::Both(api, portal)),
            (Some(api), None) => Some(Self::Api(api)),
            (None, Some(portal)) => Some(Self::Portal(portal)),
            (None, None) => None,
        }
    }

    fn get_api(&self) -> Option<&BaseApiContract> {
        match self {
            Self::Api(contract) | Self::Both(contract, _) => Some(contract),
            Self::Portal(_) => None,
        }
    }

    fn get_portal(&self) -> Option<&BasePortalContract> {
        match self {
            Self::Portal(contract) | Self::Both(_, contract) => Some(contract),
            Self::Api(_) => None,
        }
    }

    fn api_first<T>(
        &self,
        api: impl FnOnce(&BaseApiContract) -> T,
        portal: impl FnOnce(&BasePortalContract) -> T,
    ) -> T {
        match self {
            Self::Api(contract) | Self::Both(contract, _) => api(contract),
            Self::Portal(contract) => portal(contract),
        }
    }

    fn portal_first<T>(
        &self,
        portal: impl FnOnce(&BasePortalContract) -> T,
        api: impl FnOnce(&BaseApiContract) -> T,
    ) -> T {
        match self {
            Self::Portal(contract) | Self::Both(_, contract) => portal(contract),
            Self::Api(contract) => api(contract),
        }
    }

    fn try_api_first<T>(
        &self,
        api: impl FnOnce(&BaseApiContract) -> anyhow::Result<T>,
        portal: impl FnOnce(&BasePortalContract) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        match self {
            Self::Api(contract) => api(contract),
            Self::Portal(contract) => portal(contract),
            Self::Both(api_contract, portal_contract) => {
                let value = api(api_contract)?;
                portal(portal_contract)?;

                Ok(value)
            }
        }
    }

    fn try_api_first_option<T>(
        &self,
        api: impl FnOnce(&BaseApiContract) -> anyhow::Result<Option<T>>,
        portal: impl FnOnce(&BasePortalContract) -> anyhow::Result<Option<T>>,
    ) -> anyhow::Result<Option<T>> {
        match self {
            Self::Api(contract) => api(contract),
            Self::Portal(contract) => portal(contract),
            Self::Both(api_contract, portal_contract) => {
                let api_value = api(api_contract)?;
                let portal_value = portal(portal_contract)?;

                Ok(api_value.or(portal_value))
            }
        }
    }

    fn api_first_option<T>(
        &self,
        api: impl FnOnce(&BaseApiContract) -> Option<T>,
        portal: impl FnOnce(&BasePortalContract) -> Option<T>,
    ) -> Option<T> {
        match self {
            Self::Api(contract) => api(contract),
            Self::Portal(contract) => portal(contract),
            Self::Both(api_contract, portal_contract) => {
                api(api_contract).or_else(|| portal(portal_contract))
            }
        }
    }

    fn portal_first_option<T>(
        &self,
        portal: impl FnOnce(&BasePortalContract) -> Option<T>,
        api: impl FnOnce(&BaseApiContract) -> Option<T>,
    ) -> Option<T> {
        match self {
            Self::Api(contract) => api(contract),
            Self::Portal(contract) => portal(contract),
            Self::Both(api_contract, portal_contract) => {
                portal(portal_contract).or_else(|| api(api_contract))
            }
        }
    }
}

fn parse_procedure_url(url: &str) -> Option<String> {
    let url = Url::parse(url).ok()?;
    matches!(url.scheme(), "http" | "https" | "mailto").then(|| url.to_string())
}

fn parse_api_date(date: &str) -> anyhow::Result<Date> {
    Date::strptime("%Y-%m-%d", date).with_context(|| format!("Invalid date: {date}"))
}

fn parse_optional_api_date(date: &str) -> anyhow::Result<Option<Date>> {
    (!date.is_empty()).then(|| parse_api_date(date)).transpose()
}

fn parse_optional_api_id(id: &str) -> anyhow::Result<Option<usize>> {
    (!id.is_empty())
        .then(|| id.parse().with_context(|| format!("Invalid id: {id}")))
        .transpose()
}

fn parse_api_execution_deadline(days: i32) -> anyhow::Result<usize> {
    usize::try_from(days).with_context(|| format!("Invalid execution deadline: {days}"))
}

fn euros_to_currency(euros: f64) -> Currency {
    Currency((euros * 100.0).round() as isize)
}

fn optional_currency(euros: f64) -> Option<Currency> {
    (euros != 0.0).then(|| euros_to_currency(euros))
}

fn api_cpvs(cpvs: &Option<Vec<BaseApiCpv>>) -> anyhow::Result<Vec<ContractCpv>> {
    cpvs.iter()
        .flatten()
        .map(|cpv| {
            Ok(ContractCpv {
                code: parse_cpv(&cpv.code)?,
                value: optional_currency(cpv.value),
                main: parse_api_cpv_kind(&cpv.kind)?,
            })
        })
        .collect()
}

fn parse_api_cpv_kind(kind: &str) -> anyhow::Result<bool> {
    match kind.trim() {
        "Principal" => Ok(true),
        "Complementar" => Ok(false),
        _ => anyhow::bail!("Unknown CPV type: {kind}"),
    }
}

fn parse_cpv(code: &str) -> anyhow::Result<CpvCode> {
    let code = code.trim();
    CpvCode::parse(code).ok_or_else(|| anyhow::anyhow!("Unknown CPV code: {code}"))
}

fn api_list(list: &Option<Vec<Text>>) -> Vec<String> {
    list.iter()
        .flatten()
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .unique()
        .collect()
}

fn parse_procedure_type(value: &str) -> anyhow::Result<Option<ProcedureType>> {
    use ProcedureType::*;
    Ok(Some(match value.trim() {
        "" => return Ok(None),
        "Ajuste Direto Regime Geral" => DirectAward,
        "Ajuste Direto Regime Geral ao abrigo do artigo 7º da Lei n.º 30/2021, de 21.05" => {
            DirectAwardRuralFires
        }
        "Ajuste direto simplificado" => SimplifiedDirectAward,
        "Ajuste direto simplificado ao abrigo da Lei n.º 30/2021, de 21.05" => {
            SimplifiedDirectAwardSpecialMeasures
        }
        "Consulta Prévia" => PriorConsultation,
        "Consulta prévia ao abrigo do artigo 7º da Lei n.º 30/2021, de 21.05" => {
            PriorConsultationRuralFires
        }
        "Consulta Prévia Simplificada" => SimplifiedPriorConsultation,
        "Concurso público" => PublicTender,
        "Concurso público simplificado" => SimplifiedPublicTender,
        "Concurso limitado por prévia qualificação" => RestrictedTender,
        "Concurso limitado por prévia qualificação simplificado" => SimplifiedRestrictedTender,
        "Procedimento de negociação" => NegotiatedProcedure,
        "Diálogo concorrencial" => CompetitiveDialogue,
        "Parceria para a inovação" => InnovationPartnership,
        "Ao abrigo de acordo-quadro (art.º 258.º)" => FrameworkAgreementArt258,
        "Ao abrigo de acordo-quadro (art.º 259.º)" => FrameworkAgreementArt259,
        "Disponibilização de bens móveis" => GoodsProvision,
        "Serviços sociais e outros serviços específicos" => SocialAndOtherSpecificServices,
        "Concurso de conceção simplificado" => SimplifiedDesignContest,
        "Concurso de ideias simplificado" => SimplifiedIdeasContest,
        "Setores especiais – isenção parte II" => SpecialSectorsExemption,
        "Contratação excluída II" => ExcludedContracting,
        value => anyhow::bail!("Unknown procedure type: {value}"),
    }))
}

fn parse_contract_types(values: Vec<String>) -> anyhow::Result<Vec<ContractType>> {
    values
        .iter()
        .map(|value| parse_contract_type(value))
        .collect()
}

fn parse_contract_type(value: &str) -> anyhow::Result<ContractType> {
    Ok(match value {
        "Aquisição de bens móveis" => ContractType::GoodsAcquisition,
        "Aquisição de serviços" => ContractType::ServicesAcquisition,
        "Concessão de obras públicas" => ContractType::PublicWorksConcession,
        "Concessão de serviços públicos" => ContractType::PublicServicesConcession,
        "Empreitadas de obras públicas" => ContractType::PublicWorks,
        "Locação de bens móveis" => ContractType::GoodsLease,
        "Sociedade" => ContractType::Partnership,
        "Outros" => ContractType::Other,
        // The portal has more details of the type in parentheses. Seen so far:
        // "Outros Tipos (Não Preenchido)"
        // "Outros Tipos (Exploração de atividade comercial)"
        // "Outros Tipos (Concessão de exploração de bens do domínio público)"
        // "Outros Tipos (Prestação do Serviço Universal)"
        // We may want to come back to this and keep the detail so its shown to the user.
        value if value.starts_with("Outros Tipos (") => ContractType::Other,
        _ => anyhow::bail!("Unknown contract type: {value}"),
    })
}

fn parse_execution_places(values: Vec<String>) -> anyhow::Result<Vec<ExecutionPlace>> {
    values
        .iter()
        .map(|value| parse_execution_place(value))
        .process_results(|places| places.unique().collect())
}

fn parse_execution_place(value: &str) -> anyhow::Result<ExecutionPlace> {
    // A few old contracts have bad execution places, so we hardcode the fix for each.
    match value {
        "Lisboa, Lisboa, Lisboa" => return Ok(ExecutionPlace::Municipality(Municipality::Lisboa)),
        "Portugal, Castelo Branco, Oleiros, Freguesia de Amieira"
        | "Portugal, Castelo Branco, Oleiros, Freguesia de Estreito-Vilar Barroco" => {
            return Ok(ExecutionPlace::Municipality(Municipality::Oleiros));
        }
        _ => {}
    };

    let parts = value
        .split(", ")
        // "Portugal, Porto, Todos" should mean the same as "Portugal, Porto"
        .filter(|part| !EXECUTION_PLACE_PLACEHOLDERS.contains(part))
        .collect_vec();

    find_execution_place(&parts).with_context(|| format!("Unknown execution place: {value}"))
}

fn find_execution_place(parts: &[&str]) -> Option<ExecutionPlace> {
    match parts {
        [country] => {
            let country = Country::from_label(country)?;
            Some(ExecutionPlace::Country(country))
        }
        [country, region] => {
            let country = Country::from_label(country)?;
            let region = Region::from_label(country, region)?;
            Some(ExecutionPlace::Region(region))
        }
        [country, region, municipality] => {
            let country = Country::from_label(country)?;
            let region = Region::from_label(country, region)?;
            let municipality = Municipality::from_label(region, municipality)?;
            Some(ExecutionPlace::Municipality(municipality))
        }
        _ => None,
    }
}

fn join_entities(sources: &Sources, role: ContractRole) -> anyhow::Result<Vec<ContractEntity>> {
    let entities = match *sources {
        Sources::Api(api) => api_contract_entities(api, role)?,
        Sources::Portal(portal) => portal_contract_entities(portal, role),
        Sources::Both(api, portal) => {
            let api = api_contract_entities(api, role)?;
            portal_contract_entities(portal, role)
                .into_iter()
                .map(|portal| join_entity(portal, &api))
                .collect()
        }
    };
    Ok(unique_entities(entities))
}

// The data is messy enough that the same NIF can show up twice on one contract for different
// entries (contract 4801091 has two different entries with NIF 980560241) and this would break stuff.
fn unique_entities(entities: Vec<ContractEntity>) -> Vec<ContractEntity> {
    let mut seen = HashSet::new();
    entities
        .into_iter()
        .filter(|entity| match &entity.entity.id {
            Some(id) => seen.insert(id.clone()),
            None => true,
        })
        .collect()
}

fn join_entity(portal: ContractEntity, api: &[ContractEntity]) -> ContractEntity {
    let Some(api) = api.iter().find(|api| api.entity.id == portal.entity.id) else {
        return portal;
    };

    ContractEntity {
        entity: portal.entity,
        portal_id: portal.portal_id,
        ..api.clone()
    }
}

fn api_contract_entities(
    contract: &BaseApiContract,
    role: ContractRole,
) -> anyhow::Result<Vec<ContractEntity>> {
    let entities = match role {
        ContractRole::Contracting => &contract.contracting,
        ContractRole::Contracted => &contract.contracted,
    };
    entities
        .iter()
        .flatten()
        .map(|entity| {
            Ok(ContractEntity {
                contract_id: contract.id,
                role,
                entity: api_entity(
                    &entity.nif,
                    entity.description.as_deref().unwrap_or_default(),
                ),
                portal_id: None,
                source: ContractSource::BaseApi,
                location: api_entity_location(&entity.nuts_description, &entity.country_code)?,
                entity_type: parse_entity_type(&entity.entity_type)?,
                activity: parse_entity_activity(&entity.activity)?,
                sme: Some(entity.sme.as_deref() == Some("Sim")),
            })
        })
        .collect()
}

fn portal_contract_entities(
    contract: &BasePortalContract,
    role: ContractRole,
) -> Vec<ContractEntity> {
    let entities = match role {
        ContractRole::Contracting => &contract.contracting,
        ContractRole::Contracted => &contract.contracted,
    };
    entities
        .iter()
        .flatten()
        .map(|entity| ContractEntity {
            contract_id: contract.id,
            role,
            entity: portal_entity(entity),
            portal_id: Some(entity.id),
            source: ContractSource::BasePortal,
            location: None,
            entity_type: None,
            activity: None,
            sme: None,
        })
        .collect()
}

fn portal_entity_id(nif: &str, portal_id: u64) -> String {
    // Without a NIF, only the portal id identifies the entity, so use it in the format `p-<portalBaseId>`
    nif_entity_id(nif).unwrap_or_else(|| format!("p-{portal_id}"))
}

/// Turns a NIF as written on a contract into its `entity_id`, so that all spellings of one NIF
/// (`pt 500 074 372`, `PT500074372`, `500074372`) group into one entity.
///
/// `None` when the NIF has no letter or digit, like `-`.
fn nif_entity_id(nif: &str) -> Option<String> {
    // Keep only letters, digits and dashes, in uppercase, so "pt 500 074 372" becomes "PT500074372"
    let nif = nif
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect::<String>()
        .to_ascii_uppercase();

    if !nif.chars().any(|c| c.is_ascii_alphanumeric()) {
        return None;
    }

    // Drop the PT of a Portuguese NIF, so "PT500074372" and "500074372" are the same entity
    let portuguese = nif.strip_prefix("PT").unwrap_or(&nif);
    if is_digits(portuguese, 9) {
        return Some(portuguese.to_string());
    }

    // Other countries' ids can only lose their dashes and prefix when their letters tell the country,
    // as one with only digits, like "06-1821721", could turn into another entity's Portuguese NIF
    let compact = nif.replace('-', "");

    // Spanish NIFs have 9 characters, with a letter at the start, the end or both
    let spanish = compact.strip_prefix("ES").unwrap_or(&compact);
    if spanish.len() == 9 && is_digits(&spanish[1..8], 7) && !is_digits(spanish, 9) {
        return Some(spanish.to_string());
    }

    // Dutch VAT numbers have 9 digits, a B and 2 digits
    let dutch = compact.strip_prefix("NL").unwrap_or(&compact);
    if let Some((number, suffix)) = dutch.split_once('B')
        && is_digits(number, 9)
        && is_digits(suffix, 2)
    {
        return Some(format!("NL{dutch}"));
    }

    Some(nif)
}

fn is_digits(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_digit())
}

fn api_contestants(contestants: &Option<Vec<Text>>) -> Vec<Entity> {
    contestants
        .iter()
        .flatten()
        .map(|contestant| {
            // contestants come as "NIF-Name", and a hidden NIF is "-", so they come as "--Name"
            // splitting that on the first dash would leave "-Name" as the name, so it's handled first
            let (nif, description) = match contestant.strip_prefix("--") {
                Some(description) => ("", description),
                None => contestant.split_once('-').unwrap_or(("", contestant)),
            };
            api_entity(nif, description)
        })
        .collect()
}

fn api_invitees(invitees: &Option<Vec<BaseApiInvitee>>) -> Vec<Entity> {
    invitees
        .iter()
        .flatten()
        .map(|invitee| {
            api_entity(
                &invitee.nif,
                invitee.description.as_deref().unwrap_or_default(),
            )
        })
        .collect()
}

fn api_entity(nif: &str, description: &str) -> Entity {
    Entity {
        // Without a NIF, the API has nothing else to identify the entity by
        id: nif_entity_id(nif),
        nif: clean_nif(nif),
        description: description.trim().to_string(),
    }
}

fn portal_entities(entities: &[BasePortalEntity]) -> Vec<Entity> {
    entities.iter().map(portal_entity).collect()
}

fn portal_entity(entity: &BasePortalEntity) -> Entity {
    Entity {
        id: Some(portal_entity_id(&entity.nif, entity.id)),
        nif: clean_nif(&entity.nif),
        description: entity.description.to_string(),
    }
}

fn api_entity_location(
    region: &Option<Text>,
    country_code: &Option<Text>,
) -> anyhow::Result<Option<String>> {
    let region = region.as_ref().and_then(Text::non_empty);
    let country = parse_api_country(country_code)?.map(Country::label);
    Ok(match (region, country) {
        (Some(region), Some(country)) => Some(format!("{region}, {country}")),
        (region, country) => region.or(country.map(str::to_string)),
    })
}

fn parse_api_country(code: &Option<Text>) -> anyhow::Result<Option<Country>> {
    let Some(code) = code.as_ref().and_then(Text::non_empty) else {
        return Ok(None);
    };
    let country =
        Country::from_iso3(&code).with_context(|| format!("Unknown country code: {code}"))?;
    Ok(Some(country))
}

fn parse_entity_type(value: &Option<Text>) -> anyhow::Result<Option<EntityType>> {
    let Some(value) = value.as_ref().and_then(Text::non_empty) else {
        return Ok(None);
    };
    let entity_type = EntityType::from_label(value.trim())
        .with_context(|| format!("Unknown entity type: {value}"))?;
    Ok(Some(entity_type))
}

fn parse_entity_activity(value: &Option<Text>) -> anyhow::Result<Option<EntityActivity>> {
    let Some(value) = value.as_ref().and_then(Text::non_empty) else {
        return Ok(None);
    };
    let activity = EntityActivity::from_label(value.trim())
        .with_context(|| format!("Unknown entity activity: {value}"))?;
    Ok(Some(activity))
}

fn clean_nif(nif: &str) -> Option<String> {
    match nif.trim() {
        "" | "-" => None,
        nif => Some(nif.to_string()),
    }
}

fn portal_documents(documents: &[BasePortalDocument]) -> Vec<Document> {
    documents
        .iter()
        .map(|document| Document {
            id: document.id,
            description: document.description.to_string(),
        })
        .collect()
}

fn parse_portal_date(date: &str) -> anyhow::Result<Date> {
    Date::strptime("%d-%m-%Y", date).with_context(|| format!("Invalid date: {date}"))
}

fn parse_portal_euros(euros: &str) -> anyhow::Result<Currency> {
    // 5.611,10 €
    let cents = euros.trim().trim_end_matches(" €").replace(['.', ','], "");

    let cents = cents
        .parse()
        .with_context(|| format!("Invalid price: {euros}"))?;

    Ok(Currency(cents))
}

fn parse_portal_execution_deadline(deadline: &str) -> anyhow::Result<usize> {
    deadline
        .trim()
        .trim_end_matches(" dias")
        .parse()
        .with_context(|| format!("Invalid execution deadline: {deadline}"))
}

fn parse_portal_list(list: &str, separator: &str) -> Vec<String> {
    list.split(separator)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unique()
        .map(str::to_string)
        .collect()
}

fn parse_portal_cpvs(codes: &str, values: &str, kinds: &str) -> anyhow::Result<Vec<ContractCpv>> {
    if codes.trim().is_empty() {
        return Ok(vec![]);
    }

    let codes = codes.split('|').collect_vec();
    let values = values.split('|').collect_vec();
    let kinds = kinds.split('|').collect_vec();
    anyhow::ensure!(
        codes.len() == values.len() && codes.len() == kinds.len(),
        "CPV codes, values and types don't match: {codes:?}, {values:?}, {kinds:?}"
    );

    izip!(codes, values, kinds)
        .map(|(code, value, kind)| {
            Ok(ContractCpv {
                code: parse_cpv(code)?,
                value: parse_portal_cpv_value(value)?,
                main: parse_portal_cpv_kind(kind)?,
            })
        })
        .collect()
}

fn parse_portal_cpv_kind(kind: &str) -> anyhow::Result<bool> {
    match kind.trim() {
        "Principal" => Ok(true),
        "Suplementar" | "-" => Ok(false),
        _ => anyhow::bail!("Unknown CPV type: {kind}"),
    }
}

fn parse_portal_cpv_value(value: &str) -> anyhow::Result<Option<Currency>> {
    let value = value.trim();
    if value == CPV_VALUE_UNSET {
        return Ok(None);
    }

    // 61428.54 € or 1.006E7 €
    let euros = value
        .trim_end_matches(" €")
        .parse()
        .with_context(|| format!("Invalid CPV value: {value}"))?;

    Ok(optional_currency(euros))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_place_from_its_labels() {
        for &place in ExecutionPlace::ALL {
            let text = match place {
                ExecutionPlace::Country(country) => country.label().to_string(),
                ExecutionPlace::Region(region) => {
                    format!("{}, {}", region.country().label(), region.label())
                }
                ExecutionPlace::Municipality(municipality) => format!(
                    "{}, {}, {}",
                    municipality.region().country().label(),
                    municipality.region().label(),
                    municipality.label()
                ),
            };
            assert_eq!(parse_execution_place(&text).unwrap(), place, "{text}");
        }
    }

    #[test]
    fn parses_execution_place_variants() {
        macro_rules! assert_parsing {
            ($($value:literal => $kind:ident::$variant:ident,)*) => {
                $(assert_eq!(parse_execution_place($value).unwrap(), ExecutionPlace::$kind($kind::$variant), "{}", $value);)*
            };
        }

        assert_parsing! {
            "República Checa" => Country::Czechia,
            "Centro-Africana (República)" => Country::CentralAfricanRepublic,
            "Antárctica" => Country::Antarctica,
            "Egipto" => Country::Egypt,
            "Emiratos Árabes Unidos" => Country::UnitedArabEmirates,
            "Moldova" => Country::Moldova,
            "Niger" => Country::Niger,
            "Quirguizistão" => Country::Kyrgyzstan,
            "São Martinho (parte francesa)" => Country::SaintMartin,
            "Coreia (República Popular Democrática da)" => Country::NorthKorea,
            "Coreia (República da)" => Country::SouthKorea,
            "Macedónia (Antiga República Jugoslava da)" => Country::NorthMacedonia,
            "Rússia (Federação da)" => Country::Russia,
            "Taiwan (Província da China)" => Country::Taiwan,
            "Bangladexe" => Country::Bangladesh,
            "Burquina Fasso" => Country::BurkinaFaso,
            "Salvador" => Country::ElSalvador,
            "Ilhas Falkland" => Country::FalklandIslands,
            "Ilhas Feroe" => Country::FaroeIslands,
            "Ilhas Virgens" => Country::UnitedStatesVirginIslands,
            "Ilhas Virgens (Estados Unidos)" => Country::UnitedStatesVirginIslands,
            "Koweit" => Country::Kuwait,
            "Mianmar/Birmânia" => Country::Myanmar,
            "Congo-Kinshasa" => Country::DemocraticRepublicOfTheCongo,
            "Congo-Brazzaville" => Country::RepublicOfTheCongo,
            "San Marino" => Country::SanMarino,
            "Seychelles" => Country::Seychelles,
            "Seri Lanca" => Country::SriLanka,
            "Território Britânicodo Oceano Índico" => Country::BritishIndianOceanTerritory,
            "Santa Sé" => Country::VaticanCity,
            "Suiça" => Country::Switzerland,
            "Timor Leste" => Country::EastTimor,
            "Timor 'PORT'" => Country::EastTimor,
            "Portugal, Consulados situados no estrangeiro" => Region::Consulates,
            "Portugal, Consulado situados no estrangeiro" => Region::Consulates,
            "Portugal, Aveiro, Oliveira de Azemeis" => Municipality::OliveiraDeAzemeis,
            "Portugal, Beja, Almodovar" => Municipality::Almodovar,
            "Portugal, Braganca" => Region::BragancaDistrict,
            "Portugal, Braganca, Alfandega da Fé" => Municipality::AlfandegaDaFe,
            "Portugal, Braganca, Freixo Espada a Cinta" => Municipality::FreixoDeEspadaACinta,
            "Portugal, Faro, Vila Real Sto Antonio" => Municipality::VilaRealDeSantoAntonio,
            "Portugal, Guarda, Fig. Castelo Rodrigo" => Municipality::FigueiraDeCasteloRodrigo,
            "Portugal, Guarda, Meda" => Municipality::Meda,
            "Portugal, Guarda, Vila Nova de Foz Coa" => Municipality::VilaNovaDeFozCoa,
            "Portugal, Leiria, Pedrogão Grande" => Municipality::PedrogaoGrande,
            "Portugal, Região Autónoma da Madeira" => Region::Madeira,
            "Portugal, Região Autónoma dos Açores" => Region::Azores,
            "Portugal, Região Autónoma dos Açores, Angra do Heroismo" => Municipality::AngraDoHeroismo,
            "Portugal, Santarém, Constancia" => Municipality::Constancia,
            "Portugal, Santarém, Ferreira do Zezere" => Municipality::FerreiraDoZezere,
            "Portugal, Setúbal, Grandola" => Municipality::Grandola,
            "Portugal, Vila Real, Sta Marta de Penaguião" => Municipality::SantaMartaDePenaguiao,
            "Portugal, Porto, Todos" => Region::PortoDistrict,
            "Portugal, Distrito não determinado, Concelho não determinado" => Country::Portugal,
            "Lisboa, Lisboa, Lisboa" => Municipality::Lisboa,
            "Portugal, Castelo Branco, Oleiros, Freguesia de Amieira" => Municipality::Oleiros,
            "Portugal, Castelo Branco, Oleiros, Freguesia de Estreito-Vilar Barroco" => Municipality::Oleiros,
        }
    }

    #[test]
    fn rejects_unknown_places() {
        for value in [
            "",
            "Atlântida",
            "Espanha, Lisboa",
            "Portugal, Atlântida",
            "Portugal, Lisboa, Meda",
            "Portugal, Lisboa, Oeiras, Algés",
        ] {
            assert!(parse_execution_place(value).is_err(), "{value}");
        }
    }

    #[test]
    fn deduplicates_places_after_parsing() {
        let values = vec![
            "Portugal, Distrito não determinado, Concelho não determinado".to_string(),
            "Portugal".to_string(),
        ];
        assert_eq!(
            parse_execution_places(values).unwrap(),
            [ExecutionPlace::Country(Country::Portugal)]
        );
    }

    #[test]
    fn parses_entity_types_and_activities() {
        let text = |value: &str| Some(serde_json::from_value::<Text>(value.into()).unwrap());

        for &entity_type in EntityType::ALL {
            let parsed = parse_entity_type(&text(entity_type.label())).unwrap();
            assert_eq!(parsed, Some(entity_type));
        }
        for &activity in EntityActivity::ALL {
            let parsed = parse_entity_activity(&text(activity.label())).unwrap();
            assert_eq!(parsed, Some(activity));
        }

        let parsed = parse_entity_activity(&text("Proteção Social")).unwrap();
        assert_eq!(parsed, Some(EntityActivity::SocPro));

        assert_eq!(parse_entity_type(&None).unwrap(), None);
        assert_eq!(parse_entity_type(&text(" ")).unwrap(), None);
        assert!(parse_entity_type(&text("Desconhecido")).is_err());
        assert!(parse_entity_activity(&text("Desconhecido")).is_err());
    }

    #[test]
    fn parses_procedure_urls() {
        for (url, expected) in [
            (
                " https://www.cm-silves.pt/a?b=1 ",
                Some("https://www.cm-silves.pt/a?b=1"),
            ),
            ("https:/www.iefp.pt", Some("https://www.iefp.pt/")),
            ("http://10.13.46.115/a", Some("http://10.13.46.115/a")),
            (
                "mailto:geral@cm-grandola.pt",
                Some("mailto:geral@cm-grandola.pt"),
            ),
            ("", None),
            ("file:///C:/SCAN/contrato.PDF", None),
            ("javascript:alert(1)", None),
        ] {
            assert_eq!(parse_procedure_url(url).as_deref(), expected, "{url}");
        }
    }

    #[test]
    fn parses_portal_cpvs() {
        let codes = "44512000-2 | 42715000-1";
        let values = "4585.0 €  | Inexistente";
        let kinds = "Suplementar | Principal";

        assert_eq!(
            parse_portal_cpvs(codes, values, kinds).unwrap(),
            [
                ContractCpv {
                    code: parse_cpv("44512000-2").unwrap(),
                    value: Some(Currency(458500)),
                    main: false,
                },
                ContractCpv {
                    code: parse_cpv("42715000-1").unwrap(),
                    value: None,
                    main: true,
                },
            ]
        );
        assert_eq!(parse_portal_cpvs("", "", "").unwrap(), []);
        assert!(parse_portal_cpvs(codes, "4585.0 €", kinds).is_err());
        assert!(parse_portal_cpvs(codes, values, "Principal").is_err());
    }

    #[test]
    fn parses_portal_cpv_values() {
        for (value, cents) in [
            ("59790.05 € ", Some(5979005)),
            ("1.006E7 € ", Some(1006000000)),
            ("-100113.9 € ", Some(-10011390)),
            ("0.0 € ", None),
            ("Inexistente", None),
        ] {
            let parsed = parse_portal_cpv_value(value).unwrap();
            assert_eq!(parsed, cents.map(Currency), "{value}");
        }
        assert!(parse_portal_cpv_value("abc").is_err());
    }

    #[test]
    fn parses_cpv_kinds() {
        assert!(parse_api_cpv_kind("Principal").unwrap());
        assert!(!parse_api_cpv_kind("Complementar").unwrap());
        assert!(parse_api_cpv_kind("Outro").is_err());

        assert!(parse_portal_cpv_kind("Principal").unwrap());
        assert!(!parse_portal_cpv_kind("Suplementar").unwrap());
        assert!(!parse_portal_cpv_kind(" - ").unwrap());
        assert!(parse_portal_cpv_kind("Outro").is_err());
    }

    #[test]
    fn drops_empty_nifs() {
        assert_eq!(clean_nif(""), None);
        assert_eq!(clean_nif(" "), None);
        assert_eq!(clean_nif(" - "), None);
        assert_eq!(clean_nif(" 500077568 "), Some("500077568".to_string()));
        assert_eq!(clean_nif("ES-B98938541"), Some("ES-B98938541".to_string()));
    }

    #[test]
    fn groups_entities_by_nif_or_portal_id() {
        let cases = [
            ("500077568", Some("500077568")),
            ("PT500074372", Some("500074372")),
            ("B98938541", Some("B98938541")),
            ("ES-B98938541", Some("B98938541")),
            ("B-46193827", Some("B46193827")),
            ("ES-A-17225178", Some("A17225178")),
            ("W-0021849-E", Some("W0021849E")),
            ("36510075-J", Some("36510075J")),
            ("Y0331164-R", Some("Y0331164R")),
            ("814614723B01", Some("NL814614723B01")),
            ("NL814614723B01", Some("NL814614723B01")),
            // Would look like a Portuguese NIF without the dash
            ("06-1821721", Some("06-1821721")),
            ("GB414435966", Some("GB414435966")),
            ("ES", Some("ES")),
            ("pt 500 074 372", Some("500074372")),
            ("PT5000743720", Some("PT5000743720")),
            ("47-4577320", Some("47-4577320")),
            ("", None),
            (" - ", None),
            (".", None),
        ];
        for (nif, expected) in cases {
            assert_eq!(nif_entity_id(nif).as_deref(), expected, "{nif:?}");
        }

        assert_eq!(portal_entity_id("PT500074372", 11076), "500074372");
        assert_eq!(portal_entity_id("-", 3034527), "p-3034527");
        assert_eq!(api_entity("-", "").id, None);
    }

    #[test]
    fn keeps_one_entity_per_id() {
        let entity = |nif| ContractEntity {
            contract_id: 1,
            role: ContractRole::Contracted,
            entity: api_entity(nif, ""),
            portal_id: None,
            source: ContractSource::BaseApi,
            location: None,
            entity_type: None,
            activity: None,
            sme: None,
        };
        let entities = unique_entities(vec![entity("1"), entity("1"), entity("-"), entity("-")]);
        let ids = entities
            .iter()
            .map(|e| e.entity.id.as_deref())
            .collect_vec();
        assert_eq!(ids, [Some("1"), None, None]);
    }

    #[test]
    fn parses_api_and_portal_dates() {
        let date = jiff::civil::date(2023, 1, 5);
        assert_eq!(parse_api_date("2023-01-05").unwrap(), date);
        assert_eq!(parse_api_date("2023-1-5").unwrap(), date);
        assert_eq!(parse_portal_date("05-01-2023").unwrap(), date);
        assert_eq!(parse_portal_date("5-1-2023").unwrap(), date);
        assert!(parse_api_date("05-01-2023").is_err());
        assert!(parse_portal_date("2023-01-05").is_err());
    }
}
