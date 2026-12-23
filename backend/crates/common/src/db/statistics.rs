use jiff::ToSpan;
use jiff_sqlx::{Date, ToSqlx};
use serde::{Deserialize, Serialize};

use crate::db::ContractDatabase;

#[derive(Default, Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Statistics {
    pub total_spent_last_365_days: i64,
    pub contracts_last_365_days: i64,
    pub total_spent_last_30_days: i64,
    pub contracts_last_30_days: i64,
    pub total_spent_last_7_days: i64,
    pub contracts_last_7_days: i64,
}

impl ContractDatabase {
    pub async fn get_statistics(&self) -> sqlx::Result<Statistics> {
        let today = jiff::ZonedDateTime::now().date();
        // Today counts as one of the days of each window
        let last_365_days_start = today - 364.days();
        let last_30_days_start = today - 29.days();
        let last_7_days_start = today - 6.days();

        let stats = sqlx::query_as!(
            Statistics,
            r#"
            WITH daily AS (
              SELECT *
              FROM contract_spent_daily
              WHERE date >= $1
            )
            SELECT
              COALESCE(SUM(amount), 0)::BIGINT AS "total_spent_last_365_days!: i64",
              COALESCE(SUM(count), 0)::BIGINT AS "contracts_last_365_days!: i64",

              COALESCE(SUM(CASE WHEN date >= $2 THEN amount END), 0)::BIGINT
                AS "total_spent_last_30_days!: i64",
              COALESCE(SUM(CASE WHEN date >= $2 THEN count END), 0)::BIGINT
                AS "contracts_last_30_days!: i64",

              COALESCE(SUM(CASE WHEN date >= $3 THEN amount END), 0)::BIGINT
                AS "total_spent_last_7_days!: i64",
              COALESCE(SUM(CASE WHEN date >= $3 THEN count END), 0)::BIGINT
                AS "contracts_last_7_days!: i64"
            FROM daily;

            "#,
            last_365_days_start.to_sqlx() as Date,
            last_30_days_start.to_sqlx() as Date,
            last_7_days_start.to_sqlx() as Date
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(stats)
    }

    pub async fn refresh_statistics_view(&self) -> sqlx::Result<()> {
        sqlx::query!("REFRESH MATERIALIZED VIEW contract_spent_daily")
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::{Contract, Currency};

    use super::*;
    use sqlx::PgPool;

    async fn insert_test_contract(
        contract_database: &ContractDatabase,
        id: u64,
        date: jiff::civil::Date,
        price: isize,
    ) {
        let contract = Contract {
            id,
            publication_date: date,
            signing_date: Some(date),
            initial_contractual_price: Currency(price),
            ..Contract::default()
        };

        contract_database
            .insert_batch(&[contract], &[])
            .await
            .unwrap();
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn test_compute_statistics_empty_database(pg_pool: PgPool) {
        let db = ContractDatabase::new(pg_pool);
        db.refresh_statistics_view().await.unwrap();
        let stats = db.get_statistics().await.unwrap();

        assert_eq!(stats.total_spent_last_365_days, 0);
        assert_eq!(stats.contracts_last_365_days, 0);
        assert_eq!(stats.total_spent_last_30_days, 0);
        assert_eq!(stats.contracts_last_30_days, 0);
        assert_eq!(stats.total_spent_last_7_days, 0);
        assert_eq!(stats.contracts_last_7_days, 0);
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn test_compute_statistics_with_recent_contracts(pg_pool: PgPool) {
        let today = jiff::ZonedDateTime::now().date();

        let db = ContractDatabase::new(pg_pool);

        insert_test_contract(&db, 1, today - 6.days(), 1000).await;
        insert_test_contract(&db, 2, today - 7.days(), 2000).await;
        insert_test_contract(&db, 3, today - 30.days(), 3000).await;

        db.refresh_statistics_view().await.unwrap();
        let stats = db.get_statistics().await.unwrap();

        assert_eq!(stats.total_spent_last_365_days, 6000);
        assert_eq!(stats.contracts_last_365_days, 3);
        assert_eq!(stats.total_spent_last_30_days, 3000);
        assert_eq!(stats.contracts_last_30_days, 2);
        assert_eq!(stats.total_spent_last_7_days, 1000);
        assert_eq!(stats.contracts_last_7_days, 1);
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn test_compute_statistics_old_contracts_excluded(pg_pool: PgPool) {
        let today = jiff::ZonedDateTime::now().date();

        let db = ContractDatabase::new(pg_pool);

        insert_test_contract(&db, 1, today - 365.days(), 5000).await;
        insert_test_contract(&db, 2, today - 364.days(), 1000).await;

        db.refresh_statistics_view().await.unwrap();
        let stats = db.get_statistics().await.unwrap();

        assert_eq!(stats.total_spent_last_365_days, 1000);
        assert_eq!(stats.contracts_last_365_days, 1);
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn test_compute_statistics_income_not_spent(pg_pool: PgPool) {
        let today = jiff::ZonedDateTime::now().date();

        let db = ContractDatabase::new(pg_pool);

        insert_test_contract(&db, 1, today - 1.days(), 1000).await;
        insert_test_contract(&db, 2, today - 1.days(), -400).await;

        db.refresh_statistics_view().await.unwrap();
        let stats = db.get_statistics().await.unwrap();

        assert_eq!(stats.total_spent_last_7_days, 1000);
        assert_eq!(stats.contracts_last_7_days, 2);
    }
}
