-- Ephemeral Vault System Database Schema

-- Ephemeral sessions table
CREATE TABLE IF NOT EXISTS ephemeral_sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    parent_wallet VARCHAR(255) NOT NULL,
    ephemeral_wallet VARCHAR(255) NOT NULL UNIQUE,
    vault_pda VARCHAR(255) NOT NULL UNIQUE,
    session_start TIMESTAMP WITH TIME ZONE NOT NULL,
    session_expiry TIMESTAMP WITH TIME ZONE NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT true,
    total_deposited_sol DECIMAL(20, 9) NOT NULL DEFAULT 0,
    total_spent_sol DECIMAL(20, 9) NOT NULL DEFAULT 0,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_parent_wallet (parent_wallet),
    INDEX idx_ephemeral_wallet (ephemeral_wallet),
    INDEX idx_vault_pda (vault_pda),
    INDEX idx_session_expiry (session_expiry),
    INDEX idx_is_active (is_active)
);

-- Vault delegations table
CREATE TABLE IF NOT EXISTS vault_delegations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id UUID NOT NULL REFERENCES ephemeral_sessions(id),
    vault_pda VARCHAR(255) NOT NULL,
    delegate_wallet VARCHAR(255) NOT NULL,
    approved_at TIMESTAMP WITH TIME ZONE NOT NULL,
    revoked_at TIMESTAMP WITH TIME ZONE,
    max_amount DECIMAL(20, 8) NOT NULL,
    used_amount DECIMAL(20, 8) NOT NULL DEFAULT 0,
    status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE' CHECK (status IN ('ACTIVE', 'REVOKED', 'EXPIRED')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_session_id (session_id),
    INDEX idx_vault_pda (vault_pda),
    INDEX idx_delegate_wallet (delegate_wallet),
    INDEX idx_status (status)
);

-- Vault transactions table
CREATE TABLE IF NOT EXISTS vault_transactions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id UUID NOT NULL REFERENCES ephemeral_sessions(id),
    transaction_type VARCHAR(20) NOT NULL CHECK (transaction_type IN ('DEPOSIT', 'TRADE', 'WITHDRAWAL', 'CLEANUP')),
    amount DECIMAL(20, 9) NOT NULL,
    solana_tx_signature VARCHAR(88),
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'CONFIRMED', 'FAILED')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    INDEX idx_session_id (session_id),
    INDEX idx_transaction_type (transaction_type),
    INDEX idx_status (status),
    INDEX idx_created_at (created_at)
);

-- Ephemeral keypairs table (encrypted storage)
CREATE TABLE IF NOT EXISTS ephemeral_keypairs (
    session_id UUID PRIMARY KEY REFERENCES ephemeral_sessions(id),
    encrypted_keypair BYTEA NOT NULL,
    encryption_method VARCHAR(50) NOT NULL DEFAULT 'AES-256-GCM',
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- Session analytics table
CREATE TABLE IF NOT EXISTS session_analytics (
    session_id UUID PRIMARY KEY REFERENCES ephemeral_sessions(id),
    total_trades INTEGER NOT NULL DEFAULT 0,
    total_volume DECIMAL(20, 8) NOT NULL DEFAULT 0,
    avg_trade_size DECIMAL(20, 8) NOT NULL DEFAULT 0,
    session_duration INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

