use anyhow::Context;
use sqlx::{PgConnection, PgPool, types::Json};

use crate::{Contract, ContractEntity};

use entity::insert_contract_entities_batch;

pub mod entity;
pub mod statistics;

#[derive(Debug, Clone, Copy, PartialEq, sqlx::Type)]
#[sqlx(type_name = "contract_role", rename_all = "snake_case")]
pub enum ContractRole {
    Contracting,
    Contracted,
}

#[derive(Debug, Clone)]
pub struct ContractDatabase {
    pub(crate) pool: PgPool,
}

#[derive(clap::Parser)]
pub struct PostgresConfig {
    #[clap(long, env = "POSTGRES_HOST", default_value = "localhost")]
    pub postgres_host: String,
    #[clap(long, env = "POSTGRES_PORT", default_value = "5432")]
    pub postgres_port: u16,
    #[clap(long, env = "POSTGRES_USER", default_value = "contratopublico")]
    pub postgres_user: String,
    #[clap(long, env = "POSTGRES_PASSWORD", default_value = "contratopublico")]
    pub postgres_password: String,
    #[clap(long, env = "POSTGRES_DB", default_value = "contratopublico")]
    pub postgres_db: String,
}

impl PostgresConfig {
    pub async fn connect(&self) -> anyhow::Result<PgPool> {
        let options = sqlx::postgres::PgConnectOptions::new()
            .host(&self.postgres_host)
            .port(self.postgres_port)
            .username(&self.postgres_user)
            .password(&self.postgres_password)
            .database(&self.postgres_db);

        let pg_pool = PgPool::connect_with(options)
            .await
            .context("Failed to connect to database")?;

        sqlx::migrate!("../../migrations")
            .run(&pg_pool)
            .await
            .context("Failed to run migrations")?;

        Ok(pg_pool)
    }
}

impl ContractDatabase {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_contract(&self, id: u64) -> Result<Option<Contract>, sqlx::Error> {
        let contract = sqlx::query_file_scalar!("queries/get_contract.sql", id as i64)
            .fetch_optional(&self.pool)
            .await?;

        Ok(contract.map(|contract| contract.0))
    }

    pub async fn delete_contracts(&self, ids: &[i64]) -> Result<(), sqlx::Error> {
        // ON DELETE CASCADE also deletes every row of these contracts in the relationship tables
        sqlx::query("DELETE FROM contracts WHERE id = ANY($1)")
            .bind(ids)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Deletes every contract, along with the entities.
    pub async fn delete_all_contracts(&self) -> Result<(), sqlx::Error> {
        sqlx::query("TRUNCATE contracts CASCADE")
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn insert_batch(
        &self,
        contracts: &[Contract],
        entities: &[ContractEntity],
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        // Delete the old version of contracts already joined, so their relationships are replaced
        // This is done in one batch so the entity statistics trigger runs only once
        delete_contracts_batch(&mut tx, contracts).await?;

        insert_contracts_batch(&mut tx, contracts).await?;

        // One batch so the entity statistics trigger runs only once
        insert_contract_entities_batch(&mut tx, entities).await?;

        tx.commit().await
    }
}

/// Collects one field of every row into its own vector, to bind as a Postgres array.
///
/// Batched queries take each column as an array and turn them back into rows with
/// `UNNEST($1::bigint[], $2::text[], ...)` or match them with `= ANY($1)`.
pub fn column<'a, R, T>(rows: &'a [R], f: impl FnMut(&'a R) -> T) -> Vec<T> {
    rows.iter().map(f).collect()
}

async fn delete_contracts_batch(
    tx: &mut PgConnection,
    contracts: &[Contract],
) -> Result<(), sqlx::Error> {
    // ON DELETE CASCADE also deletes every row of these contracts in the relationship tables
    sqlx::query("DELETE FROM contracts WHERE id = ANY($1)")
        .bind(column(contracts, |contract| contract.id as i64))
        .execute(&mut *tx)
        .await?;

    Ok(())
}

async fn insert_contracts_batch(
    tx: &mut PgConnection,
    contracts: &[Contract],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/insert_contracts.sql", Json(contracts) as _)
        .execute(&mut *tx)
        .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use sqlx::{PgPool, types::Json};

    use crate::{
        Contract, ContractCpv, ContractEntity, ContractSource, ContractType, CpvCode, Currency,
        Document, Entity, ProcedureType,
        db::{ContractDatabase, ContractRole},
        eforms::{EntityActivity, EntityType},
        location::{Country, ExecutionPlace, Municipality},
    };

    #[sqlx::test(migrations = "../../migrations")]
    async fn enum_labels_decode_from_sqlx_and_json(pg_pool: PgPool) -> sqlx::Result<()> {
        macro_rules! assert_decodes {
            ($($type:ty => $name:literal,)*) => {
                $(sqlx::query_as::<_, ($type, Json<$type>)>(concat!(
                    "SELECT t, to_json(t) FROM unnest(enum_range(NULL::", $name, ")) t"
                ))
                .fetch_all(&pg_pool)
                .await?;)*
            };
        }

        assert_decodes! {
            ContractType => "contract_type",
            ProcedureType => "procedure_type",
            EntityType => "entity_type",
            EntityActivity => "entity_activity",
        }

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn test_db(pg_pool: PgPool) -> sqlx::Result<()> {
        let contract = Contract {
            id: 1,
            procedure_type: Some(ProcedureType::DirectAward),
            publication_date: jiff::civil::date(2023, 1, 15),
            signing_date: Some(jiff::civil::date(2023, 2, 1)),
            object_brief_description: "Test contract for software development".to_string(),
            initial_contractual_price: Currency(100000),
            description: Some("Detailed description of the contract".to_string()),
            contracting: vec![Entity {
                id: Some("123456789".to_string()),
                nif: Some("123456789".to_string()),
                description: "Test Contracting Entity".to_string(),
            }],
            contracted: vec![Entity {
                id: None,
                nif: None,
                description: "Test Contracted Entity".to_string(),
            }],
            cpvs: vec![
                ContractCpv {
                    code: CpvCode::parse("72000000-5").unwrap(),
                    value: Some(Currency(60000)),
                    main: true,
                },
                ContractCpv {
                    code: CpvCode::parse("48000000-8").unwrap(),
                    value: None,
                    main: false,
                },
            ],
            regime: Some("Public".to_string()),
            contract_status: Some("Active".to_string()),
            non_written_contract_justification_types: vec!["Emergency".to_string()],
            contract_types: vec![ContractType::GoodsAcquisition, ContractType::Other],
            execution_deadline_days: 90,
            execution_places: vec![
                ExecutionPlace::Municipality(Municipality::Oeiras),
                ExecutionPlace::Country(Country::Spain),
            ],
            contract_fundamentation_type: "Legal basis".to_string(),
            contestants: vec![
                Entity {
                    id: Some("123456789".to_string()),
                    nif: Some("123456789".to_string()),
                    description: "Test Contracting Entity".to_string(),
                },
                Entity {
                    id: Some("p-7".to_string()),
                    nif: None,
                    description: "Test Contestant Entity".to_string(),
                },
            ],
            invitees: vec![],
            documents: Some(vec![Document {
                id: 1,
                description: "Contract specification document".to_string(),
            }]),
            contracting_procedure_url: Some("https://example.com/procedure".to_string()),
            announcement_id: Some(12345),
            direct_award_fundamentation_type: Some("Urgency".to_string()),
            observations: Some("Additional observations".to_string()),
            end_of_contract_type: Some("Completion".to_string()),
            close_date: Some(jiff::civil::date(2023, 5, 1)),
            total_effective_price: Some(Currency(95000)),
            causes_deadline_change: Some("Technical delays".to_string()),
            causes_price_change: Some("Scope reduction".to_string()),
            estimated_base_price: Some(Currency(120000)),
            award_decision_date: Some(jiff::civil::date(2023, 1, 20)),
            framework_agreement_description: Some("Framework agreement".to_string()),
            special_measures: Some("PRR".to_string()),
            ambient_criteria: true,
        };

        let db = ContractDatabase::new(pg_pool);

        assert_eq!(None, db.get_contract(contract.id).await?);

        let entity = |role, entity: &Entity| ContractEntity {
            contract_id: contract.id,
            role,
            entity: entity.clone(),
            portal_id: None,
            source: ContractSource::BasePortal,
            location: None,
            entity_type: None,
            activity: None,
            sme: None,
        };
        let entities = [
            entity(ContractRole::Contracting, &contract.contracting[0]),
            entity(ContractRole::Contracted, &contract.contracted[0]),
        ];
        db.insert_batch(std::slice::from_ref(&contract), &entities)
            .await?;

        let mut expected = contract.clone();
        expected.contestants[1].id = None;
        let contract_from_db = db.get_contract(contract.id).await?;
        assert_eq!(Some(expected), contract_from_db);

        db.delete_all_contracts().await?;

        assert_eq!(None, db.get_contract(contract.id).await?);

        Ok(())
    }
}
