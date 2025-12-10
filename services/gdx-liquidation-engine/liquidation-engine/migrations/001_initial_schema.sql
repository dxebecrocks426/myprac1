-- Liquidation Engine Database Schema

-- Liquidations table (all liquidation events)
CREATE TABLE IF NOT EXISTS liquidations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    position_id UUID NOT NULL,
    position_owner VARCHAR(255) NOT NULL,
    liquidator VARCHAR(255) NOT NULL,
    symbol VARCHAR(50) NOT NULL,
    liquidation_type VARCHAR(10) NOT NULL CHECK (liquidation_type IN ('PARTIAL', 'FULL')),
    liquidated_size DECIMAL(20, 8) NOT NULL,
    liquidation_price DECIMAL(20, 8) NOT NULL,
    margin_before DECIMAL(20, 8) NOT NULL,
    margin_after DECIMAL(20, 8) NOT NULL,
    unrealized_pnl DECIMAL(20, 8) NOT NULL,
    liquidator_reward DECIMAL(20, 8) NOT NULL,
    bad_debt DECIMAL(20, 8) NOT NULL DEFAULT 0,
    solana_tx_signature VARCHAR(88),
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'CONFIRMED', 'FAILED')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    confirmed_at TIMESTAMP WITH TIME ZONE,
    INDEX idx_position_id (position_id),
    INDEX idx_liquidator (liquidator),
    INDEX idx_symbol (symbol),
    INDEX idx_status (status),
    INDEX idx_created_at (created_at)
);

-- Liquidation queue (priority queue for liquidations)
CREATE TABLE IF NOT EXISTS liquidation_queue (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    position_id UUID NOT NULL UNIQUE,
    margin_ratio DECIMAL(10, 6) NOT NULL,
    priority_score DECIMAL(10, 6) NOT NULL,
    last_attempt_at TIMESTAMP WITH TIME ZONE,
    attempt_count INTEGER NOT NULL DEFAULT 0,
    status VARCHAR(20) NOT NULL DEFAULT 'QUEUED' CHECK (status IN ('QUEUED', 'PROCESSING', 'COMPLETED', 'FAILED')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_position_id (position_id),
    INDEX idx_margin_ratio (margin_ratio),
    INDEX idx_priority_score (priority_score),
    INDEX idx_status (status)
);

-- Insurance fund transactions
CREATE TABLE IF NOT EXISTS insurance_fund_transactions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    transaction_type VARCHAR(20) NOT NULL CHECK (transaction_type IN ('DEPOSIT', 'BAD_DEBT', 'WITHDRAWAL')),
    amount DECIMAL(20, 8) NOT NULL,
    balance_before DECIMAL(20, 8) NOT NULL,
    balance_after DECIMAL(20, 8) NOT NULL,
    related_liquidation_id UUID REFERENCES liquidations(id),
    solana_tx_signature VARCHAR(88),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_transaction_type (transaction_type),
    INDEX idx_related_liquidation_id (related_liquidation_id),
    INDEX idx_created_at (created_at)
);

-- Liquidator statistics
CREATE TABLE IF NOT EXISTS liquidator_stats (
    liquidator_address VARCHAR(255) PRIMARY KEY,
    total_liquidations INTEGER NOT NULL DEFAULT 0,
    total_rewards DECIMAL(20, 8) NOT NULL DEFAULT 0,
    successful_liquidations INTEGER NOT NULL DEFAULT 0,
    failed_liquidations INTEGER NOT NULL DEFAULT 0,
    last_liquidation_at TIMESTAMP WITH TIME ZONE,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_total_rewards (total_rewards),
    INDEX idx_last_liquidation_at (last_liquidation_at)
);

-- Failed liquidations (for retry logic)
CREATE TABLE IF NOT EXISTS failed_liquidations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    position_id UUID NOT NULL,
    error_message TEXT NOT NULL,
    error_type VARCHAR(50) NOT NULL,
    retry_count INTEGER NOT NULL DEFAULT 0,
    last_retry_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_position_id (position_id),
    INDEX idx_error_type (error_type),
    INDEX idx_retry_count (retry_count)
);

