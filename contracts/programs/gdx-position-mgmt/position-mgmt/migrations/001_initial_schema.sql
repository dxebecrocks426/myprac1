-- Position Management Database Schema

-- Positions table (current and historical)
CREATE TABLE IF NOT EXISTS positions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner VARCHAR(255) NOT NULL,
    symbol VARCHAR(50) NOT NULL,
    side VARCHAR(10) NOT NULL CHECK (side IN ('LONG', 'SHORT')),
    size DECIMAL(20, 8) NOT NULL,
    entry_price DECIMAL(20, 8) NOT NULL,
    margin DECIMAL(20, 8) NOT NULL,
    leverage INTEGER NOT NULL,
    unrealized_pnl DECIMAL(20, 8) NOT NULL DEFAULT 0,
    realized_pnl DECIMAL(20, 8) NOT NULL DEFAULT 0,
    funding_accrued DECIMAL(20, 8) NOT NULL DEFAULT 0,
    liquidation_price DECIMAL(20, 8) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'OPEN' CHECK (status IN ('OPEN', 'CLOSING', 'CLOSED', 'LIQUIDATING')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_owner (owner),
    INDEX idx_symbol (symbol),
    INDEX idx_status (status),
    INDEX idx_owner_symbol (owner, symbol)
);

-- Position modifications audit trail
CREATE TABLE IF NOT EXISTS position_modifications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    position_id UUID NOT NULL REFERENCES positions(id),
    modification_type VARCHAR(20) NOT NULL CHECK (modification_type IN ('INCREASE', 'DECREASE', 'ADD_MARGIN', 'REMOVE_MARGIN')),
    size_delta DECIMAL(20, 8),
    margin_delta DECIMAL(20, 8),
    price DECIMAL(20, 8),
    tx_signature VARCHAR(88),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_position_id (position_id),
    INDEX idx_created_at (created_at)
);

-- PnL snapshots (hourly/daily)
CREATE TABLE IF NOT EXISTS pnl_snapshots (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    position_id UUID NOT NULL REFERENCES positions(id),
    unrealized_pnl DECIMAL(20, 8) NOT NULL,
    realized_pnl DECIMAL(20, 8) NOT NULL,
    mark_price DECIMAL(20, 8) NOT NULL,
    margin_ratio DECIMAL(10, 6) NOT NULL,
    snapshot_time TIMESTAMP WITH TIME ZONE NOT NULL,
    interval_type VARCHAR(10) NOT NULL CHECK (interval_type IN ('HOURLY', 'DAILY')),
    INDEX idx_position_id (position_id),
    INDEX idx_snapshot_time (snapshot_time),
    INDEX idx_interval_type (interval_type)
);

-- User trading statistics
CREATE TABLE IF NOT EXISTS user_statistics (
    user_id VARCHAR(255) PRIMARY KEY,
    total_positions_opened INTEGER NOT NULL DEFAULT 0,
    total_positions_closed INTEGER NOT NULL DEFAULT 0,
    total_realized_pnl DECIMAL(20, 8) NOT NULL DEFAULT 0,
    win_rate DECIMAL(5, 4),
    profit_factor DECIMAL(10, 4),
    total_volume DECIMAL(20, 8) NOT NULL DEFAULT 0,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- Risk metrics per user
CREATE TABLE IF NOT EXISTS risk_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id VARCHAR(255) NOT NULL,
    total_exposure DECIMAL(20, 8) NOT NULL,
    total_collateral DECIMAL(20, 8) NOT NULL,
    margin_ratio DECIMAL(10, 6) NOT NULL,
    liquidation_risk_score DECIMAL(5, 4) NOT NULL,
    calculated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_user_id (user_id),
    INDEX idx_calculated_at (calculated_at)
);

