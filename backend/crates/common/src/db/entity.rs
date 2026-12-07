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

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use crate::{
        Contract, ContractType, Currency, Entity, EntityDetails, ProcedureType,
        db::ContractDatabase,
    };

    fn contract(
        id: u64,
        day: i8,
        price: isize,
        contracting: Option<&str>,
        contracted: Option<&str>,
    ) -> Contract {
        let entity = |id: Option<&str>| {
            vec![Entity {
                id: id.map(str::to_string),
                nif: None,
                description: format!("Name {day}"),
            }]
        };

        Contract {
            id,
            publication_date: jiff::civil::date(2026, 1, day),
            initial_contractual_price: Currency(price),
            contracting: entity(contracting),
            contracted: entity(contracted),
            contract_types: vec![ContractType::GoodsAcquisition, ContractType::Other],
            procedure_type: (day == 1).then_some(ProcedureType::DirectAward),
            ..Contract::default()
        }
    }

    async fn assert_entity_statistics_match_recompute(db: &ContractDatabase) -> sqlx::Result<()> {
        let expected_by_table = [
            (
                "entity_daily",
                "SELECT entity_id, role, publication_date, count(*), sum(price) FROM entities GROUP BY 1, 2, 3",
            ),
            (
                "entity_contract_types",
                "SELECT entity_id, role, contract_type, count(*), sum(price) FROM entities, unnest(contract_types) AS contract_type GROUP BY 1, 2, 3",
            ),
            (
                "entity_procedure_types",
                "SELECT entity_id, role, procedure_type, count(*), sum(price) FROM entities GROUP BY 1, 2, 3",
            ),
            (
                "entity_names",
                "SELECT entity_id, description, count(*) FROM entities GROUP BY 1, 2",
            ),
            (
                "entity_counterparties",
                "SELECT a.entity_id, a.role, b.entity_id, count(*), sum(a.price) FROM entities a JOIN entities b ON b.contract_id = a.contract_id AND b.role <> a.role GROUP BY 1, 2, 3",
            ),
        ];

        for (table, expected) in expected_by_table {
            let differences: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                r#"
                WITH entities AS (
                    SELECT e.contract_id, e.role, e.entity_id, e.description, c.publication_date,
                        c.initial_contractual_price AS price, c.contract_types, c.procedure_type
                    FROM contract_entities e
                    JOIN contracts c ON c.id = e.contract_id
                    WHERE e.entity_id IS NOT NULL
                ),
                expected AS ({expected})
                SELECT count(*) FROM (
                    (TABLE {table} EXCEPT TABLE expected)
                    UNION ALL
                    (TABLE expected EXCEPT TABLE {table})
                ) AS differences
                "#
            )))
            .fetch_one(&db.pool)
            .await?;

            assert_eq!(differences, 0, "{table} differs from a full recompute");
        }

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn entity_statistics_match_a_full_recompute(pg_pool: PgPool) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);

        let contracts = [
            contract(1, 1, 100, Some("A"), Some("B")),
            contract(2, 1, 200, Some("A"), None),
            contract(3, 2, 300, Some("B"), Some("A")),
        ];
        db.insert_batch(&contracts, &[], &[]).await?;
        assert_entity_statistics_match_recompute(&db).await?;

        let rejoined = [
            contract(1, 2, 150, Some("A"), Some("C")),
            contract(2, 1, 200, Some("B"), Some("A")),
        ];
        db.insert_batch(&rejoined, &[], &[]).await?;
        assert_entity_statistics_match_recompute(&db).await?;

        db.delete_contracts(&[3]).await?;
        assert_entity_statistics_match_recompute(&db).await?;

        db.delete_all_contracts().await?;
        assert_entity_statistics_match_recompute(&db).await?;

        Ok(())
    }

}
