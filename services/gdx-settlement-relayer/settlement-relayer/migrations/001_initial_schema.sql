-- Settlement Relayer Database Schema (SQLite)

-- Pending trades awaiting settlement
CREATE TABLE IF NOT EXISTS pending_trades (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    symbol TEXT NOT NULL,
    side TEXT NOT NULL CHECK (side IN ('LONG', 'SHORT')),
    quantity REAL NOT NULL,
    price REAL NOT NULL,
    timestamp INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'SETTLED', 'FAILED')),
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_user_symbol ON pending_trades(user_id, symbol);
CREATE INDEX IF NOT EXISTS idx_status ON pending_trades(status);
CREATE INDEX IF NOT EXISTS idx_timestamp ON pending_trades(timestamp);

-- Settlement batches
CREATE TABLE IF NOT EXISTS settlement_batches (
    id TEXT PRIMARY KEY,
    batch_id TEXT UNIQUE NOT NULL,
    merkle_root TEXT NOT NULL,
    trade_count INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'CONFIRMED', 'FAILED')),
    tx_signature TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    confirmed_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_batch_status ON settlement_batches(status);
CREATE INDEX IF NOT EXISTS idx_batch_created_at ON settlement_batches(created_at);

-- Settlement history (on-chain transaction records)
CREATE TABLE IF NOT EXISTS settlement_history (
    id TEXT PRIMARY KEY,
    batch_id TEXT NOT NULL,
    tx_signature TEXT UNIQUE NOT NULL,
    status TEXT NOT NULL,
    confirmation_time_ms INTEGER,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (batch_id) REFERENCES settlement_batches(batch_id)
);

CREATE INDEX IF NOT EXISTS idx_history_batch_id ON settlement_history(batch_id);
CREATE INDEX IF NOT EXISTS idx_history_tx_signature ON settlement_history(tx_signature);

-- Failed settlements (for retry)
CREATE TABLE IF NOT EXISTS failed_settlements (
    id TEXT PRIMARY KEY,
    batch_id TEXT NOT NULL,
    error_message TEXT,
    retry_count INTEGER NOT NULL DEFAULT 0,
    last_retry_at TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_failed_retry_count ON failed_settlements(retry_count);
CREATE INDEX IF NOT EXISTS idx_failed_last_retry ON failed_settlements(last_retry_at);

