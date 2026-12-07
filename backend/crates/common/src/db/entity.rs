use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, types::Json};

use crate::{
    Contract, ContractSource, ContractType, EntityDetails, EntityPortalId, ProcedureType,
    db::{ContractDatabase, ContractRole},
};

pub(crate) async fn insert_contract_entities_batch(
    tx: &mut PgConnection,
    contracts: &[Contract],
) -> Result<(), sqlx::Error> {
    let mut contract_ids = vec![];
    let mut roles = vec![];
    let mut entity_ids = vec![];
    let mut nifs = vec![];
    let mut descriptions = vec![];

    for contract in contracts {
        let contracting = contract
            .contracting
            .iter()
            .map(|e| (ContractRole::Contracting, e));
        let contracted = contract
            .contracted
            .iter()
            .map(|e| (ContractRole::Contracted, e));

        for (role, entity) in contracting.chain(contracted) {
            contract_ids.push(contract.id as i64);
            roles.push(role);
            entity_ids.push(entity.id.as_deref());
            nifs.push(entity.nif.as_deref());
            descriptions.push(entity.description.as_str());
        }
    }

    sqlx::query!(
        r#"
        INSERT INTO contract_entities (
            contract_id, role, entity_id, nif, description,
            publication_date, price, contract_types, procedure_type
        )
        SELECT
            e.contract_id, e.role, e.entity_id, e.nif, e.description,
            c.publication_date, c.initial_contractual_price, c.contract_types, c.procedure_type
        FROM UNNEST($1::bigint[], $2::contract_role[], $3::text[], $4::text[], $5::text[])
            AS e (contract_id, role, entity_id, nif, description)
        JOIN contracts c ON c.id = e.contract_id
        "#,
        &contract_ids,
        &roles as &[ContractRole],
        &entity_ids as &[Option<&str>],
        &nifs as &[Option<&str>],
        &descriptions as &[&str],
    )
    .execute(&mut *tx)
    .await?;

    Ok(())
}

pub(crate) async fn insert_portal_id(
    tx: &mut PgConnection,
    portal_id: &EntityPortalId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO entity_portal_ids (contract_id, entity_id, portal_id) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
        portal_id.contract_id as i64,
        portal_id.entity_id,
        portal_id.portal_id as i64
    )
    .execute(&mut *tx)
    .await?;

    Ok(())
}
