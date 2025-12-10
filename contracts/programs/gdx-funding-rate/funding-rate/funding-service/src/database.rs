use sqlx::{PgPool, Pool, Postgres};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::sync::Arc;
use rust_decimal::Decimal;

#[derive(Debug, Clone)]
pub struct FundingRateRecord {
    pub id: Uuid,
    pub symbol: String,
    pub timestamp: DateTime<Utc>,
    pub funding_rate: Decimal,
    pub mark_price: Decimal,
    pub index_price: Decimal,
    pub premium_index: Decimal,
    pub interest_rate: Decimal,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct FundingPayment {
    pub id: Uuid,
    pub position_id: Uuid,
    pub symbol: String,
    pub payment_timestamp: DateTime<Utc>,
    pub funding_rate: Decimal,
    pub position_size: Decimal,
    pub payment_amount: Decimal,
    pub payment_direction: String,
    pub solana_tx_signature: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct FundingStatistics {
    pub symbol: String,
    pub date: chrono::NaiveDate,
    pub avg_funding_rate: Decimal,
    pub max_funding_rate: Decimal,
    pub min_funding_rate: Decimal,
    pub total_payments: i32,
    pub total_long_oi: Decimal,
    pub total_short_oi: Decimal,
}

pub struct Database {
    pool: Arc<Pool<Postgres>>,
}

impl Database {
    pub async fn new() -> anyhow::Result<Arc<Self>> {
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/godark_funding".to_string());
        
        let pool = PgPool::connect(&database_url).await?;
        
        Ok(Arc::new(Self {
            pool: Arc::new(pool),
        }))
    }

    pub async fn save_funding_rate(&self, record: &FundingRateRecord) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO funding_rate_history (id, symbol, timestamp, funding_rate, mark_price, index_price, premium_index, interest_rate, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
            record.id,
            record.symbol,
            record.timestamp,
            record.funding_rate,
            record.mark_price,
            record.index_price,
            record.premium_index,
            record.interest_rate,
            record.created_at
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn save_funding_sample(&self, symbol: &str, timestamp: DateTime<Utc>, funding_rate: Decimal, mark_price: Decimal, index_price: Decimal) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO funding_rate_samples (symbol, sample_timestamp, funding_rate, mark_price, index_price, created_at)
            VALUES ($1, $2, $3, $4, $5, NOW())
            "#,
            symbol,
            timestamp,
            funding_rate,
            mark_price,
            index_price
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn get_funding_history(
        &self,
        symbol: &str,
        start_time: Option<DateTime<Utc>>,
        end_time: Option<DateTime<Utc>>,
        limit: Option<i64>,
    ) -> sqlx::Result<Vec<FundingRateRecord>> {
        let mut query = String::from(
            "SELECT id, symbol, timestamp, funding_rate, mark_price, index_price, premium_index, interest_rate, created_at
            FROM funding_rate_history WHERE symbol = $1"
        );
        
        if start_time.is_some() {
            query.push_str(" AND timestamp >= $2");
        }
        if end_time.is_some() {
            query.push_str(" AND timestamp <= $3");
        }
        query.push_str(" ORDER BY timestamp DESC");
        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }
        
        let rows = sqlx::query(&query)
            .bind(symbol)
            .fetch_all(&*self.pool)
            .await?;
        
        Ok(rows.into_iter().map(|row| FundingRateRecord {
            id: row.get(0),
            symbol: row.get(1),
            timestamp: row.get(2),
            funding_rate: row.get(3),
            mark_price: row.get(4),
            index_price: row.get(5),
            premium_index: row.get(6),
            interest_rate: row.get(7),
            created_at: row.get(8),
        }).collect())
    }

    pub async fn save_funding_payment(&self, payment: &FundingPayment) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO funding_payments (id, position_id, symbol, payment_timestamp, funding_rate, position_size, payment_amount, payment_direction, solana_tx_signature, status, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
            payment.id,
            payment.position_id,
            payment.symbol,
            payment.payment_timestamp,
            payment.funding_rate,
            payment.position_size,
            payment.payment_amount,
            payment.payment_direction,
            payment.solana_tx_signature,
            payment.status,
            payment.created_at
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn get_position_payments(&self, position_id: Uuid) -> sqlx::Result<Vec<FundingPayment>> {
        let rows = sqlx::query(
            r#"
            SELECT id, position_id, symbol, payment_timestamp, funding_rate, position_size, payment_amount, payment_direction, solana_tx_signature, status, created_at
            FROM funding_payments
            WHERE position_id = $1
            ORDER BY payment_timestamp DESC
            "#
        )
        .bind(position_id)
        .fetch_all(&*self.pool)
        .await?;
        
        Ok(rows.into_iter().map(|row| FundingPayment {
            id: row.get(0),
            position_id: row.get(1),
            symbol: row.get(2),
            payment_timestamp: row.get(3),
            funding_rate: row.get(4),
            position_size: row.get(5),
            payment_amount: row.get(6),
            payment_direction: row.get(7),
            solana_tx_signature: row.get(8),
            status: row.get(9),
            created_at: row.get(10),
        }).collect())
    }

    pub async fn get_funding_statistics(&self, symbol: &str, date: chrono::NaiveDate) -> sqlx::Result<Option<FundingStatistics>> {
        let row = sqlx::query(
            r#"
            SELECT symbol, date, avg_funding_rate, max_funding_rate, min_funding_rate, total_payments, total_long_oi, total_short_oi
            FROM funding_statistics
            WHERE symbol = $1 AND date = $2
            "#
        )
        .bind(symbol)
        .bind(date)
        .fetch_optional(&*self.pool)
        .await?;
        
        if let Some(row) = row {
            Ok(Some(FundingStatistics {
                symbol: row.get(0),
                date: row.get(1),
                avg_funding_rate: row.get(2),
                max_funding_rate: row.get(3),
                min_funding_rate: row.get(4),
                total_payments: row.get(5),
                total_long_oi: row.get(6),
                total_short_oi: row.get(7),
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn save_calculation_metrics(
        &self,
        timestamp: DateTime<Utc>,
        symbol_count: i32,
        avg_latency_ms: Decimal,
        max_latency_ms: Decimal,
        error_count: i32,
    ) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO calculation_metrics (calculation_timestamp, symbol_count, avg_latency_ms, max_latency_ms, error_count, created_at)
            VALUES ($1, $2, $3, $4, $5, NOW())
            "#,
            timestamp,
            symbol_count,
            avg_latency_ms,
            max_latency_ms,
            error_count
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }
}

