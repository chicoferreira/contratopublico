use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, types::Json};

use crate::{
    ContractEntity, ContractSource, ContractType, ProcedureType,
    db::{ContractDatabase, ContractRole},
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entity {
    pub name: String,
    pub nif: Option<String>,
    pub country: Option<String>,
    pub region: Option<String>,
    pub entity_type: Option<String>,
    pub activity: Option<String>,
    pub sme: Option<bool>,
    pub found_names: Vec<EntityFoundName>,
    pub found_portal_ids: Vec<EntityFoundPortalId>,
    pub contracting: Option<EntityRoleStatistics>,
    pub contracted: Option<EntityRoleStatistics>,
}

#[derive(Debug, Serialize)]
pub struct EntityFoundName {
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct EntityFoundPortalId {
    pub id: i64,
    pub count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityRoleStatistics {
    pub daily: Vec<EntityDailyStatistic>,
    pub contract_types: Vec<EntityTypeStatistic<ContractType>>,
    pub procedure_types: Vec<EntityTypeStatistic<Option<ProcedureType>>>,
    pub biggest_contracts: Vec<EntityContract>,
    pub recent_contracts: Vec<EntityContract>,
    pub counterparty_count: i64,
    pub biggest_counterparties: Vec<EntityCounterpartyStatistic>,
    pub frequent_counterparties: Vec<EntityCounterpartyStatistic>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityContract {
    pub id: i64,
    pub object_brief_description: String,
    pub initial_contractual_price: i64,
    pub publication_date: Date,
    pub procedure_type: Option<ProcedureType>,
    pub contract_types: Vec<ContractType>,
    pub counterparties: Json<Vec<EntityCounterparty>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EntityCounterparty {
    pub id: Option<String>,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct EntityCounterpartyStatistic {
    pub id: String,
    pub nif: Option<String>,
    pub name: String,
    pub count: i64,
    pub amount: i64,
}

#[derive(Debug, Serialize)]
pub struct EntityDailyStatistic {
    pub date: Date,
    pub count: i64,
    pub amount: i64,
}

#[derive(Debug, Serialize)]
pub struct EntityTypeStatistic<T> {
    pub r#type: T,
    pub count: i64,
    pub amount: i64,
}

impl ContractDatabase {
    pub async fn get_entity(&self, id: &str) -> sqlx::Result<Option<Entity>> {
        let details_fut = sqlx::query!(
            "SELECT nif, country, region, entity_type, activity, sme FROM entity_details WHERE entity_id = $1",
            id
        )
        .fetch_optional(&self.pool);

        let names_fut = sqlx::query_as!(
            EntityFoundName,
            r#"
            SELECT description AS name, count
            FROM entity_names
            WHERE entity_id = $1
            ORDER BY count DESC, description
            "#,
            id
        )
        .fetch_all(&self.pool);

        let portal_ids_fut = sqlx::query_as!(
            EntityFoundPortalId,
            r#"
            SELECT portal_id AS id, count
            FROM entity_portal_ids
            WHERE entity_id = $1
            ORDER BY count DESC, portal_id
            "#,
            id
        )
        .fetch_all(&self.pool);

        let (details, found_names, found_portal_ids, contracting, contracted) = tokio::try_join!(
            details_fut,
            names_fut,
            portal_ids_fut,
            self.role_statistics(id, ContractRole::Contracting),
            self.role_statistics(id, ContractRole::Contracted)
        )?;

        // This list is ordered, so the first one is the most common name.
        let Some(name) = found_names.first().map(|n| n.name.clone()) else {
            return Ok(None);
        };

        Ok(Some(Entity {
            name,
            nif: details.as_ref().and_then(|d| d.nif.clone()),
            country: details.as_ref().and_then(|d| d.country.clone()),
            region: details.as_ref().and_then(|d| d.region.clone()),
            entity_type: details.as_ref().and_then(|d| d.entity_type.clone()),
            activity: details.as_ref().and_then(|d| d.activity.clone()),
            sme: details.as_ref().and_then(|d| d.sme),
            found_names,
            found_portal_ids,
            contracting,
            contracted,
        }))
    }

    async fn role_statistics(
        &self,
        id: &str,
        role: ContractRole,
    ) -> sqlx::Result<Option<EntityRoleStatistics>> {
        let daily_fut = sqlx::query_as!(
            EntityDailyStatistic,
            r#"
            SELECT publication_date AS "date: jiff_sqlx::Date", count, amount
            FROM entity_daily
            WHERE entity_id = $1 AND role = $2
            ORDER BY publication_date
            "#,
            id,
            role as ContractRole
        )
        .fetch_all(&self.pool);

        let contract_types_fut = sqlx::query_as!(
            EntityTypeStatistic::<ContractType>,
            r#"
            SELECT contract_type AS "type: ContractType", count, amount
            FROM entity_contract_types
            WHERE entity_id = $1 AND role = $2
            ORDER BY count DESC, contract_type
            "#,
            id,
            role as ContractRole
        )
        .fetch_all(&self.pool);

        let procedure_types_fut = sqlx::query_as!(
            EntityTypeStatistic::<Option<ProcedureType>>,
            r#"
            SELECT procedure_type AS "type: ProcedureType", count, amount
            FROM entity_procedure_types
            WHERE entity_id = $1 AND role = $2
            ORDER BY count DESC, procedure_type
            "#,
            id,
            role as ContractRole
        )
        .fetch_all(&self.pool);

        let biggest_contracts_fut = sqlx::query_as!(
            EntityContract,
            r#"
            SELECT
                c.id, c.object_brief_description, c.initial_contractual_price,
                c.publication_date AS "publication_date: jiff_sqlx::Date",
                c.procedure_type AS "procedure_type: ProcedureType",
                c.contract_types AS "contract_types: Vec<ContractType>",
                (
                    SELECT COALESCE(json_agg(json_build_object('id', o.entity_id, 'name', o.description)), '[]')
                    FROM contract_entities o
                    WHERE o.contract_id = e.contract_id AND o.role <> e.role
                ) AS "counterparties!: Json<Vec<EntityCounterparty>>"
            FROM contract_entities e
            JOIN contracts c ON c.id = e.contract_id
            WHERE e.entity_id = $1 AND e.role = $2
            ORDER BY e.price DESC
            LIMIT 5
            "#,
            id,
            role as ContractRole
        )
        .fetch_all(&self.pool);

        let recent_contracts_fut = sqlx::query_as!(
            EntityContract,
            r#"
            SELECT
                c.id, c.object_brief_description, c.initial_contractual_price,
                c.publication_date AS "publication_date: jiff_sqlx::Date",
                c.procedure_type AS "procedure_type: ProcedureType",
                c.contract_types AS "contract_types: Vec<ContractType>",
                (
                    SELECT COALESCE(json_agg(json_build_object('id', o.entity_id, 'name', o.description)), '[]')
                    FROM contract_entities o
                    WHERE o.contract_id = e.contract_id AND o.role <> e.role
                ) AS "counterparties!: Json<Vec<EntityCounterparty>>"
            FROM contract_entities e
            JOIN contracts c ON c.id = e.contract_id
            WHERE e.entity_id = $1 AND e.role = $2
            ORDER BY e.publication_date DESC
            LIMIT 5
            "#,
            id,
            role as ContractRole
        )
        .fetch_all(&self.pool);

        let counterparty_count_fut = sqlx::query_scalar!(
            r#"
            SELECT count(*) AS "count!"
            FROM entity_counterparties
            WHERE entity_id = $1 AND role = $2
            "#,
            id,
            role as ContractRole
        )
        .fetch_one(&self.pool);

        let biggest_counterparties_fut = sqlx::query_as!(
            EntityCounterpartyStatistic,
            r#"
            SELECT
                c.counterparty_id AS id,
                (
                    SELECT d.nif
                    FROM entity_details d
                    WHERE d.entity_id = c.counterparty_id
                ) AS "nif?",
                (
                    SELECT n.description
                    FROM entity_names n
                    WHERE n.entity_id = c.counterparty_id
                    ORDER BY n.count DESC, n.description
                    LIMIT 1
                ) AS "name!",
                c.count, c.amount
            FROM entity_counterparties c
            WHERE c.entity_id = $1 AND c.role = $2
            ORDER BY c.amount DESC, c.counterparty_id
            LIMIT 20
            "#,
            id,
            role as ContractRole
        )
        .fetch_all(&self.pool);

        let frequent_counterparties_fut = sqlx::query_as!(
            EntityCounterpartyStatistic,
            r#"
            SELECT
                c.counterparty_id AS id,
                (
                    SELECT d.nif
                    FROM entity_details d
                    WHERE d.entity_id = c.counterparty_id
                ) AS "nif?",
                (
                    SELECT n.description
                    FROM entity_names n
                    WHERE n.entity_id = c.counterparty_id
                    ORDER BY n.count DESC, n.description
                    LIMIT 1
                ) AS "name!",
                c.count, c.amount
            FROM entity_counterparties c
            WHERE c.entity_id = $1 AND c.role = $2
            ORDER BY c.count DESC, c.counterparty_id
            LIMIT 20
            "#,
            id,
            role as ContractRole
        )
        .fetch_all(&self.pool);

        let (
            daily,
            contract_types,
            procedure_types,
            biggest_contracts,
            recent_contracts,
            counterparty_count,
            biggest_counterparties,
            frequent_counterparties,
        ) = tokio::try_join!(
            daily_fut,
            contract_types_fut,
            procedure_types_fut,
            biggest_contracts_fut,
            recent_contracts_fut,
            counterparty_count_fut,
            biggest_counterparties_fut,
            frequent_counterparties_fut
        )?;

        Ok((!daily.is_empty()).then_some(EntityRoleStatistics {
            daily,
            contract_types,
            procedure_types,
            biggest_contracts,
            recent_contracts,
            counterparty_count,
            biggest_counterparties,
            frequent_counterparties,
        }))
    }
}

pub(crate) async fn insert_contract_entities_batch(
    tx: &mut PgConnection,
    entities: &[ContractEntity],
) -> Result<(), sqlx::Error> {
    let mut contract_ids = vec![];
    let mut roles = vec![];
    let mut entity_ids = vec![];
    let mut nifs = vec![];
    let mut descriptions = vec![];
    let mut portal_ids = vec![];

    for ContractEntity {
        contract_id,
        role,
        entity,
        portal_id,
        ..
    } in entities
    {
        contract_ids.push(*contract_id as i64);
        roles.push(*role);
        entity_ids.push(entity.id.as_deref());
        nifs.push(entity.nif.as_deref());
        descriptions.push(entity.description.as_str());
        portal_ids.push(portal_id.map(|id| id as i64));
    }

    sqlx::query!(
        r#"
        INSERT INTO contract_entities (
            contract_id, role, entity_id, nif, description, portal_id,
            publication_date, price, contract_types, procedure_type
        )
        SELECT
            e.contract_id, e.role, e.entity_id, e.nif, e.description, e.portal_id,
            c.publication_date, c.initial_contractual_price, c.contract_types, c.procedure_type
        FROM UNNEST($1::bigint[], $2::contract_role[], $3::text[], $4::text[], $5::text[], $6::bigint[])
            AS e (contract_id, role, entity_id, nif, description, portal_id)
        JOIN contracts c ON c.id = e.contract_id
        "#,
        &contract_ids,
        &roles as &[ContractRole],
        &entity_ids as &[Option<&str>],
        &nifs as &[Option<&str>],
        &descriptions as &[&str],
        &portal_ids as &[Option<i64>],
    )
    .execute(&mut *tx)
    .await?;

    Ok(())
}

pub(crate) async fn insert_entity_details_batch(
    tx: &mut PgConnection,
    entities: &[ContractEntity],
) -> Result<(), sqlx::Error> {
    let mut contract_ids = vec![];
    let mut entity_ids = vec![];
    let mut nifs = vec![];
    let mut sources = vec![];
    let mut countries = vec![];
    let mut regions = vec![];
    let mut entity_types = vec![];
    let mut activities = vec![];
    let mut smes = vec![];

    for entity in entities {
        let Some(entity_id) = &entity.entity.id else {
            continue;
        };

        contract_ids.push(entity.contract_id as i64);
        entity_ids.push(entity_id.as_str());
        nifs.push(entity.entity.nif.as_deref());
        sources.push(entity.source);
        countries.push(entity.country.map(|country| country.label()));
        regions.push(entity.region.as_deref());
        entity_types.push(entity.entity_type.as_deref());
        activities.push(entity.activity.as_deref());
        smes.push(entity.sme);
    }

    sqlx::query!(
        r#"
        INSERT INTO entity_details AS t (
            entity_id, contract_id, publication_date, nif, source, country, region, entity_type, activity, sme
        )
        SELECT DISTINCT ON (d.entity_id)
            d.entity_id, d.contract_id, c.publication_date, d.nif, d.source, d.country, d.region, d.entity_type,
            d.activity, d.sme
        FROM UNNEST(
            $1::bigint[], $2::text[], $3::text[], $4::contract_source[], $5::text[], $6::text[], $7::text[],
            $8::text[], $9::bool[]
        ) AS d (contract_id, entity_id, nif, source, country, region, entity_type, activity, sme)
        JOIN contracts c ON c.id = d.contract_id
        ORDER BY d.entity_id, d.source = 'base_api' DESC, c.publication_date DESC, d.contract_id DESC
        ON CONFLICT (entity_id) DO UPDATE SET
            contract_id = excluded.contract_id,
            publication_date = excluded.publication_date,
            nif = excluded.nif,
            source = excluded.source,
            country = excluded.country,
            region = excluded.region,
            entity_type = excluded.entity_type,
            activity = excluded.activity,
            sme = excluded.sme
        WHERE (excluded.source = 'base_api', excluded.publication_date, excluded.contract_id)
            >= (t.source = 'base_api', t.publication_date, t.contract_id)
        "#,
        &contract_ids,
        &entity_ids as &[&str],
        &nifs as &[Option<&str>],
        &sources as &[ContractSource],
        &countries as &[Option<&str>],
        &regions as &[Option<&str>],
        &entity_types as &[Option<&str>],
        &activities as &[Option<&str>],
        &smes as &[Option<bool>],
    )
    .execute(&mut *tx)
    .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use crate::{
        Contract, ContractEntity, ContractSource, ContractType, Currency, Entity, ProcedureType,
        db::{ContractDatabase, ContractRole},
    };

    #[derive(Clone)]
    struct TestContract {
        contract: Contract,
        entities: Vec<ContractEntity>,
    }

    impl TestContract {
        fn contracting_portal_id(mut self, portal_id: u64) -> Self {
            self.entities[0].portal_id = Some(portal_id);
            self
        }

        fn contracting_source(mut self, source: ContractSource) -> Self {
            self.entities[0].source = source;
            self
        }
    }

    fn contract(
        id: u64,
        day: i8,
        price: isize,
        contracting: Option<&str>,
        contracted: Option<&str>,
    ) -> TestContract {
        let entity = |role, entity_id: Option<&str>| ContractEntity {
            contract_id: id,
            role,
            entity: Entity {
                id: entity_id.map(str::to_string),
                nif: None,
                description: format!("Name {day}"),
            },
            portal_id: None,
            source: ContractSource::BaseApi,
            country: None,
            region: None,
            entity_type: None,
            activity: None,
            sme: None,
        };

        TestContract {
            contract: Contract {
                id,
                publication_date: jiff::civil::date(2026, 1, day),
                initial_contractual_price: Currency(price),
                contract_types: vec![ContractType::GoodsAcquisition, ContractType::Other],
                procedure_type: (day == 1).then_some(ProcedureType::DirectAward),
                ..Contract::default()
            },
            entities: vec![
                entity(ContractRole::Contracting, contracting),
                entity(ContractRole::Contracted, contracted),
            ],
        }
    }

    async fn insert(
        db: &ContractDatabase,
        contracts: impl IntoIterator<Item = TestContract>,
    ) -> sqlx::Result<()> {
        let (contracts, entities): (Vec<_>, Vec<_>) = contracts
            .into_iter()
            .map(|c| (c.contract, c.entities))
            .unzip();
        db.insert_batch(&contracts, &entities.concat()).await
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
                "entity_portal_ids",
                "SELECT entity_id, portal_id, count(*) FROM entities WHERE portal_id IS NOT NULL GROUP BY 1, 2",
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
                    SELECT e.contract_id, e.role, e.entity_id, e.description, e.portal_id, c.publication_date,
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
            contract(1, 1, 100, Some("A"), Some("B")).contracting_portal_id(7),
            contract(2, 1, 200, Some("A"), None),
            contract(3, 2, 300, Some("B"), Some("A")),
        ];
        insert(&db, contracts).await?;
        assert_entity_statistics_match_recompute(&db).await?;

        let rejoined = [
            contract(1, 2, 150, Some("A"), Some("C")).contracting_portal_id(8),
            contract(2, 1, 200, Some("B"), Some("A")),
        ];
        insert(&db, rejoined).await?;
        assert_entity_statistics_match_recompute(&db).await?;

        db.delete_contracts(&[3]).await?;
        assert_entity_statistics_match_recompute(&db).await?;

        db.delete_all_contracts().await?;
        assert_entity_statistics_match_recompute(&db).await?;

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn entity_contracts_list_the_other_role_as_counterparties(
        pg_pool: PgPool,
    ) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);
        insert(&db, [contract(1, 1, 100, Some("A"), Some("B"))]).await?;

        let entity = db.get_entity("A").await?.unwrap();
        let counterparties = &entity.contracting.unwrap().recent_contracts[0]
            .counterparties
            .0;
        assert_eq!(counterparties.len(), 1);
        assert_eq!(counterparties[0].id.as_deref(), Some("B"));
        assert!(entity.contracted.is_none());

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn entity_counterparties_are_ranked_with_their_most_common_name(
        pg_pool: PgPool,
    ) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);
        let contracts = [
            contract(1, 1, 500, Some("A"), Some("B")),
            contract(2, 3, 100, Some("A"), Some("C")),
            contract(3, 3, 100, Some("A"), Some("C")),
            contract(4, 2, 0, Some("D"), Some("C")),
        ];
        insert(&db, contracts).await?;

        let contracting = db.get_entity("A").await?.unwrap().contracting.unwrap();
        let biggest = &contracting.biggest_counterparties;
        let frequent = &contracting.frequent_counterparties;

        assert_eq!(contracting.counterparty_count, 2);

        assert_eq!((biggest[0].id.as_str(), biggest[0].amount), ("B", 500));
        assert_eq!((biggest[1].id.as_str(), biggest[1].amount), ("C", 200));

        assert_eq!((frequent[0].id.as_str(), frequent[0].count), ("C", 2));
        assert_eq!((frequent[1].id.as_str(), frequent[1].count), ("B", 1));

        assert_eq!(frequent[0].name, "Name 3");

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn entity_details_come_from_the_most_recent_api_contract(
        pg_pool: PgPool,
    ) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);

        let older = contract(1, 1, 0, Some("A"), None);
        let newer = contract(2, 2, 0, Some("A"), None);
        let newest =
            contract(3, 3, 0, Some("A"), None).contracting_source(ContractSource::BasePortal);
        let source_contract = async || {
            sqlx::query_scalar::<_, i64>("SELECT contract_id FROM entity_details")
                .fetch_one(&db.pool)
                .await
        };

        insert(&db, [newer, older.clone()]).await?;
        assert_eq!(source_contract().await?, 2);

        insert(&db, [older]).await?;
        assert_eq!(source_contract().await?, 2);

        insert(&db, [newest]).await?;
        assert_eq!(source_contract().await?, 2);

        Ok(())
    }
}
