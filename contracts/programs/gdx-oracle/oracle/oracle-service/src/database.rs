use sqlx::{PgPool, Pool, Postgres, Row};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::sync::Arc;
use rust_decimal::Decimal;

#[derive(Debug, Clone)]
pub struct PriceHistoryRecord {
    pub id: Uuid,
    pub symbol: String,
    pub timestamp: DateTime<Utc>,
    pub price: Decimal,
    pub confidence: Option<Decimal>,
    pub source: String,
    pub expo: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct OracleHealthMetric {
    pub id: Uuid,
    pub symbol: String,
    pub source: String,
    pub timestamp: DateTime<Utc>,
    pub last_update_time: Option<DateTime<Utc>>,
    pub update_frequency: Option<Decimal>,
    pub avg_confidence: Option<Decimal>,
    pub health_status: String,
}

#[derive(Debug, Clone)]
pub struct PriceDeviation {
    pub id: Uuid,
    pub symbol: String,
    pub timestamp: DateTime<Utc>,
    pub source1: String,
    pub source1_price: Decimal,
    pub source2: String,
    pub source2_price: Decimal,
    pub deviation_percentage: Decimal,
    pub alert_level: String,
}

pub struct Database {
    pool: Arc<Pool<Postgres>>,
}

impl Database {
    pub async fn new() -> anyhow::Result<Arc<Self>> {
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/godark_oracle".to_string());
        
        let pool = PgPool::connect(&database_url).await?;
        
        Ok(Arc::new(Self {
            pool: Arc::new(pool),
        }))
    }

    pub async fn save_price_history(&self, record: &PriceHistoryRecord) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO price_history (id, symbol, timestamp, price, confidence, source, expo, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(&record.id)
        .bind(&record.symbol)
        .bind(&record.timestamp)
        .bind(&record.price)
        .bind(&record.confidence)
        .bind(&record.source)
        .bind(&record.expo)
        .bind(&record.created_at)
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn get_price_history(
        &self,
        symbol: &str,
        start_time: Option<DateTime<Utc>>,
        end_time: Option<DateTime<Utc>>,
        limit: Option<i64>,
    ) -> sqlx::Result<Vec<PriceHistoryRecord>> {
        let mut query = sqlx::QueryBuilder::new(
            "SELECT id, symbol, timestamp, price, confidence, source, expo, created_at
            FROM price_history WHERE symbol = "
        );
        query.push_bind(symbol);
        
        if let Some(start) = start_time {
            query.push(" AND timestamp >= ");
            query.push_bind(start);
        }
        if let Some(end) = end_time {
            query.push(" AND timestamp <= ");
            query.push_bind(end);
        }
        query.push(" ORDER BY timestamp DESC");
        if let Some(l) = limit {
            query.push(" LIMIT ");
            query.push_bind(l);
        }
        
        let rows = query.build().fetch_all(&*self.pool).await?;
        
        Ok(rows.into_iter().map(|row| PriceHistoryRecord {
            id: row.get("id"),
            symbol: row.get("symbol"),
            timestamp: row.get("timestamp"),
            price: row.get("price"),
            confidence: row.get("confidence"),
            source: row.get("source"),
            expo: row.get("expo"),
            created_at: row.get("created_at"),
        }).collect())
    }

    pub async fn save_health_metric(&self, metric: &OracleHealthMetric) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO oracle_health_metrics (id, symbol, source, timestamp, last_update_time, update_frequency, avg_confidence, health_status, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW())
            "#,
        )
        .bind(&metric.id)
        .bind(&metric.symbol)
        .bind(&metric.source)
        .bind(&metric.timestamp)
        .bind(&metric.last_update_time)
        .bind(&metric.update_frequency)
        .bind(&metric.avg_confidence)
        .bind(&metric.health_status)
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn save_price_deviation(&self, deviation: &PriceDeviation) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO price_deviations (id, symbol, timestamp, source1, source1_price, source2, source2_price, deviation_percentage, alert_level, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NOW())
            "#,
        )
        .bind(&deviation.id)
        .bind(&deviation.symbol)
        .bind(&deviation.timestamp)
        .bind(&deviation.source1)
        .bind(&deviation.source1_price)
        .bind(&deviation.source2)
        .bind(&deviation.source2_price)
        .bind(&deviation.deviation_percentage)
        .bind(&deviation.alert_level)
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }
}

