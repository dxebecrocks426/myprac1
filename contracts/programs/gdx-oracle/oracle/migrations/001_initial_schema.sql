-- Oracle Integration & Price Feed System Database Schema

-- Price history table
CREATE TABLE IF NOT EXISTS price_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    symbol VARCHAR(50) NOT NULL,
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL,
    price DECIMAL(20, 8) NOT NULL,
    confidence DECIMAL(20, 8),
    source VARCHAR(20) NOT NULL CHECK (source IN ('PYTH', 'SWITCHBOARD', 'INTERNAL')),
    expo INTEGER NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_ph_symbol ON price_history (symbol);
CREATE INDEX IF NOT EXISTS idx_ph_timestamp ON price_history (timestamp);
CREATE INDEX IF NOT EXISTS idx_ph_symbol_timestamp ON price_history (symbol, timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_ph_source ON price_history (source);
);

-- Oracle health metrics table
CREATE TABLE IF NOT EXISTS oracle_health_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    symbol VARCHAR(50) NOT NULL,
    source VARCHAR(20) NOT NULL CHECK (source IN ('PYTH', 'SWITCHBOARD', 'INTERNAL')),
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL,
    last_update_time TIMESTAMP WITH TIME ZONE,
    update_frequency DECIMAL(10, 2), -- updates per second
    avg_confidence DECIMAL(20, 8),
    health_status VARCHAR(20) NOT NULL DEFAULT 'HEALTHY' CHECK (health_status IN ('HEALTHY', 'DEGRADED', 'DOWN')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_ohm_symbol ON oracle_health_metrics (symbol);
CREATE INDEX IF NOT EXISTS idx_ohm_source ON oracle_health_metrics (source);
CREATE INDEX IF NOT EXISTS idx_ohm_health_status ON oracle_health_metrics (health_status);
CREATE INDEX IF NOT EXISTS idx_ohm_timestamp ON oracle_health_metrics (timestamp DESC);
);

-- Price deviations table
CREATE TABLE IF NOT EXISTS price_deviations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    symbol VARCHAR(50) NOT NULL,
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL,
    source1 VARCHAR(20) NOT NULL,
    source1_price DECIMAL(20, 8) NOT NULL,
    source2 VARCHAR(20) NOT NULL,
    source2_price DECIMAL(20, 8) NOT NULL,
    deviation_percentage DECIMAL(10, 4) NOT NULL,
    alert_level VARCHAR(20) NOT NULL DEFAULT 'INFO' CHECK (alert_level IN ('INFO', 'WARNING', 'CRITICAL')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_pd_symbol ON price_deviations (symbol);
CREATE INDEX IF NOT EXISTS idx_pd_timestamp ON price_deviations (timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_pd_alert_level ON price_deviations (alert_level);
);

-- Source reliability table
CREATE TABLE IF NOT EXISTS source_reliability (
    symbol VARCHAR(50) NOT NULL,
    source VARCHAR(20) NOT NULL CHECK (source IN ('PYTH', 'SWITCHBOARD', 'INTERNAL')),
    date DATE NOT NULL,
    uptime_percentage DECIMAL(5, 2) NOT NULL DEFAULT 100.0,
    avg_latency_ms DECIMAL(10, 2) NOT NULL DEFAULT 0.0,
    error_count INTEGER NOT NULL DEFAULT 0,
    total_updates INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    PRIMARY KEY (symbol, source, date)
);

CREATE INDEX IF NOT EXISTS idx_sr_symbol ON source_reliability (symbol);
CREATE INDEX IF NOT EXISTS idx_sr_source ON source_reliability (source);
CREATE INDEX IF NOT EXISTS idx_sr_date ON source_reliability (date DESC);
);

-- Price alerts table
CREATE TABLE IF NOT EXISTS price_alerts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    symbol VARCHAR(50) NOT NULL,
    alert_type VARCHAR(50) NOT NULL CHECK (alert_type IN ('STALE_PRICE', 'LARGE_DEVIATION', 'ORACLE_DOWN', 'MANIPULATION_DETECTED', 'LOW_CONFIDENCE')),
    message TEXT NOT NULL,
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL,
    severity VARCHAR(20) NOT NULL DEFAULT 'INFO' CHECK (severity IN ('INFO', 'WARNING', 'CRITICAL')),
    resolved BOOLEAN NOT NULL DEFAULT FALSE,
    resolved_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_pa_symbol ON price_alerts (symbol);
CREATE INDEX IF NOT EXISTS idx_pa_alert_type ON price_alerts (alert_type);
CREATE INDEX IF NOT EXISTS idx_pa_severity ON price_alerts (severity);
CREATE INDEX IF NOT EXISTS idx_pa_resolved ON price_alerts (resolved);
CREATE INDEX IF NOT EXISTS idx_pa_timestamp ON price_alerts (timestamp DESC);
);

