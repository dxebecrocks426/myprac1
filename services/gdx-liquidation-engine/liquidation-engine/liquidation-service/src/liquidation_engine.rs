use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::{info, error};
use crate::position_scanner::PositionScanner;
use crate::liquidation_queue::LiquidationQueue;
use crate::liquidation_executor::LiquidationExecutor;
use crate::insurance_fund::InsuranceFund;
use crate::liquidator_rewards::LiquidatorRewards;
use crate::database::Database;
use crate::error::Result;

pub struct LiquidationEngine {
    position_scanner: Arc<PositionScanner>,
    liquidation_queue: Arc<LiquidationQueue>,
    liquidation_executor: Arc<LiquidationExecutor>,
    insurance_fund: Arc<InsuranceFund>,
    liquidator_rewards: Arc<LiquidatorRewards>,
    check_interval_ms: u64,
    queue_process_interval_ms: u64,
}

impl LiquidationEngine {
    pub fn new(
        position_scanner: Arc<PositionScanner>,
        liquidation_queue: Arc<LiquidationQueue>,
        liquidation_executor: Arc<LiquidationExecutor>,
        insurance_fund: Arc<InsuranceFund>,
    ) -> Self {
        Self {
            position_scanner,
            liquidation_queue,
            liquidation_executor,
            insurance_fund,
            liquidator_rewards: Arc::new(LiquidatorRewards::new()),
            check_interval_ms: 1000, // 1 second
            queue_process_interval_ms: 100, // 100ms
        }
    }

    /// Start the liquidation engine
    pub async fn start(&self) {
        info!("Starting Liquidation Engine");

        // Start position scanner
        let scanner = Arc::clone(&self.position_scanner);
        tokio::spawn(async move {
            scanner.start().await;
        });

        // Start queue processor
        let queue = Arc::clone(&self.liquidation_queue);
        let executor = Arc::clone(&self.liquidation_executor);
        let insurance_fund = Arc::clone(&self.insurance_fund);
        tokio::spawn(async move {
            Self::process_queue_loop(queue, executor, insurance_fund).await;
        });

        info!("Liquidation Engine started");
    }

    /// Process liquidation queue loop
    async fn process_queue_loop(
        queue: Arc<LiquidationQueue>,
        executor: Arc<LiquidationExecutor>,
        insurance_fund: Arc<InsuranceFund>,
    ) {
        let mut timer = interval(Duration::from_millis(100)); // Process every 100ms

        loop {
            timer.tick().await;

            if let Some(position_id) = queue.get_next_liquidation().await {
                info!("Processing liquidation for position: {}", position_id);

                // Execute liquidation
                // TODO: Get position details and determine liquidation type
                match executor.execute_liquidation(
                    position_id,
                    crate::liquidation_executor::LiquidationType::Full,
                ).await {
                    Ok(result) => {
                        info!("Liquidation successful: tx={}", result.tx_signature);

                        // Handle bad debt if any
                        if result.bad_debt > rust_decimal::Decimal::ZERO {
                            if let Err(e) = insurance_fund.cover_bad_debt(
                                result.bad_debt.to_string().parse::<u64>().unwrap_or(0)
                            ).await {
                                error!("Failed to cover bad debt: {:?}", e);
                            }
                        }

                        // Mark as completed
                        if let Err(e) = queue.mark_completed(position_id).await {
                            error!("Failed to mark liquidation completed: {:?}", e);
                        }
                    }
                    Err(e) => {
                        error!("Liquidation failed: {:?}", e);
                        if let Err(mark_err) = queue.mark_failed(position_id, &e.to_string()).await {
                            error!("Failed to mark liquidation failed: {:?}", mark_err);
                        }
                    }
                }
            }
        }
    }

    /// Monitor loop (main entry point)
    pub async fn monitor_loop(&self) -> Result<()> {
        self.start().await;
        
        // Keep running
        tokio::signal::ctrl_c().await
            .map_err(|e| crate::error::LiquidationError::Calculation(e.to_string()))?;
        
        Ok(())
    }
}

