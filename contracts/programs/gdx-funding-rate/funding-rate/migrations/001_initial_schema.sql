-- Funding Rate Calculation System Database Schema

-- Funding rate history table
CREATE TABLE IF NOT EXISTS funding_rate_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    symbol VARCHAR(50) NOT NULL,
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL,
    funding_rate DECIMAL(20, 10) NOT NULL,
    mark_price DECIMAL(20, 8) NOT NULL,
    index_price DECIMAL(20, 8) NOT NULL,
    premium_index DECIMAL(20, 10) NOT NULL,
    interest_rate DECIMAL(20, 10) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_symbol (symbol),
    INDEX idx_timestamp (timestamp),
    INDEX idx_symbol_timestamp (symbol, timestamp)
);

-- Funding payments table
CREATE TABLE IF NOT EXISTS funding_payments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    position_id UUID NOT NULL,
    symbol VARCHAR(50) NOT NULL,
    payment_timestamp TIMESTAMP WITH TIME ZONE NOT NULL,
    funding_rate DECIMAL(20, 10) NOT NULL,
    position_size DECIMAL(20, 8) NOT NULL,
    payment_amount DECIMAL(20, 8) NOT NULL,
    payment_direction VARCHAR(20) NOT NULL CHECK (payment_direction IN ('LONG_PAYS_SHORT', 'SHORT_PAYS_LONG')),
    solana_tx_signature VARCHAR(88),
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'CONFIRMED', 'FAILED')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_position_id (position_id),
    INDEX idx_symbol (symbol),
    INDEX idx_payment_timestamp (payment_timestamp),
    INDEX idx_status (status)
);

-- Funding rate samples table (1-second samples)
CREATE TABLE IF NOT EXISTS funding_rate_samples (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    symbol VARCHAR(50) NOT NULL,
    sample_timestamp TIMESTAMP WITH TIME ZONE NOT NULL,
    funding_rate DECIMAL(20, 10) NOT NULL,
    mark_price DECIMAL(20, 8) NOT NULL,
    index_price DECIMAL(20, 8) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_symbol (symbol),
    INDEX idx_sample_timestamp (sample_timestamp),
    INDEX idx_symbol_timestamp (symbol, sample_timestamp)
);

-- Funding statistics table (daily aggregates)
CREATE TABLE IF NOT EXISTS funding_statistics (
    symbol VARCHAR(50) NOT NULL,
    date DATE NOT NULL,
    avg_funding_rate DECIMAL(20, 10) NOT NULL,
    max_funding_rate DECIMAL(20, 10) NOT NULL,
    min_funding_rate DECIMAL(20, 10) NOT NULL,
    total_payments INTEGER NOT NULL DEFAULT 0,
    total_long_oi DECIMAL(20, 8) NOT NULL DEFAULT 0,
    total_short_oi DECIMAL(20, 8) NOT NULL DEFAULT 0,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    PRIMARY KEY (symbol, date),
    INDEX idx_symbol (symbol),
    INDEX idx_date (date)
);

-- Calculation metrics table
CREATE TABLE IF NOT EXISTS calculation_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    calculation_timestamp TIMESTAMP WITH TIME ZONE NOT NULL,
    symbol_count INTEGER NOT NULL,
    avg_latency_ms DECIMAL(10, 2) NOT NULL,
    max_latency_ms DECIMAL(10, 2) NOT NULL,
    error_count INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_calculation_timestamp (calculation_timestamp)
);

