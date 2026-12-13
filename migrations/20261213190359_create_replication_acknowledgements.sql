-- Add migration script here
CREATE TABLE replication_acknowledgements (
    secret_id UUID NOT NULL,
    target_node TEXT NOT NULL,
    acknowledged_at TIMESTAMPTZ,
    PRIMARY KEY (secret_id, target_node)
);

CREATE INDEX idx_replication_acknowledgements_pending
ON replication_acknowledgements (target_node)
WHERE acknowledged_at IS NULL;