-- Collateral Vault Management System Database Schema

-- Vaults table
CREATE TABLE IF NOT EXISTS vaults (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner VARCHAR(44) NOT NULL UNIQUE, -- Base58 encoded Pubkey
    vault_pubkey VARCHAR(44) NOT NULL UNIQUE,
    token_account VARCHAR(44) NOT NULL,
    total_balance BIGINT NOT NULL DEFAULT 0,
    locked_balance BIGINT NOT NULL DEFAULT 0,
    available_balance BIGINT NOT NULL DEFAULT 0,
    total_deposited BIGINT NOT NULL DEFAULT 0,
    total_withdrawn BIGINT NOT NULL DEFAULT 0,
    status VARCHAR(20) NOT NULL DEFAULT 'active', -- active, inactive
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_vaults_owner ON vaults (owner);
CREATE INDEX IF NOT EXISTS idx_vaults_status ON vaults (status);
CREATE INDEX IF NOT EXISTS idx_vaults_created_at ON vaults (created_at DESC);

-- Vault transactions table
CREATE TABLE IF NOT EXISTS vault_transactions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    vault_id UUID NOT NULL REFERENCES vaults(id) ON DELETE CASCADE,
    transaction_type VARCHAR(20) NOT NULL, -- deposit, withdrawal, lock, unlock, transfer
    amount BIGINT NOT NULL,
    on_chain_signature VARCHAR(88), -- Base58 encoded transaction signature
    status VARCHAR(20) NOT NULL DEFAULT 'pending', -- pending, confirmed, failed
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_vt_vault_id ON vault_transactions (vault_id);
CREATE INDEX IF NOT EXISTS idx_vt_type ON vault_transactions (transaction_type);
CREATE INDEX IF NOT EXISTS idx_vt_status ON vault_transactions (status);
CREATE INDEX IF NOT EXISTS idx_vt_timestamp ON vault_transactions (timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_vt_signature ON vault_transactions (on_chain_signature);

-- Balance snapshots table
CREATE TABLE IF NOT EXISTS balance_snapshots (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    vault_id UUID NOT NULL REFERENCES vaults(id) ON DELETE CASCADE,
    total_balance BIGINT NOT NULL,
    locked_balance BIGINT NOT NULL,
    available_balance BIGINT NOT NULL,
    snapshot_time TIMESTAMP WITH TIME ZONE NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_bs_vault_id ON balance_snapshots (vault_id);
CREATE INDEX IF NOT EXISTS idx_bs_snapshot_time ON balance_snapshots (snapshot_time DESC);

-- Reconciliation logs table
CREATE TABLE IF NOT EXISTS reconciliation_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    vault_id UUID NOT NULL REFERENCES vaults(id) ON DELETE CASCADE,
    on_chain_balance BIGINT NOT NULL,
    off_chain_balance BIGINT NOT NULL,
    discrepancy BIGINT NOT NULL, -- on_chain - off_chain
    resolved BOOLEAN NOT NULL DEFAULT FALSE,
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_rl_vault_id ON reconciliation_logs (vault_id);
CREATE INDEX IF NOT EXISTS idx_rl_resolved ON reconciliation_logs (resolved);
CREATE INDEX IF NOT EXISTS idx_rl_timestamp ON reconciliation_logs (timestamp DESC);

-- Audit trail table
CREATE TABLE IF NOT EXISTS audit_trail (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    vault_id UUID REFERENCES vaults(id) ON DELETE SET NULL,
    action_type VARCHAR(50) NOT NULL, -- initialize, deposit, withdraw, lock, unlock, transfer, etc.
    actor VARCHAR(44) NOT NULL, -- Pubkey of the actor
    details JSONB, -- Additional details as JSON
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_at_vault_id ON audit_trail (vault_id);
CREATE INDEX IF NOT EXISTS idx_at_action_type ON audit_trail (action_type);
CREATE INDEX IF NOT EXISTS idx_at_actor ON audit_trail (actor);
CREATE INDEX IF NOT EXISTS idx_at_timestamp ON audit_trail (timestamp DESC);

-- Function to update updated_at timestamp
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

-- Trigger to automatically update updated_at
CREATE TRIGGER update_vaults_updated_at BEFORE UPDATE ON vaults
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

