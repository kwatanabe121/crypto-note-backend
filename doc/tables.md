# auth related tables

- users
    - id: uuid
    - email: varchar
    - name: varchar
    - display_name: varchar
    - current_user_master_key_id: uuid
    - created_at: timestamptz
    - updated_at: timestamptz

- passkeys
    - id: uuid
    - user_id: uuid
    - encrypted_name: bytea
    - name_encryption_user_master_key_id: uuid
    - credential_id: bytea unique
    - cred_data: text
    - created_at: timestamptz
    - last_used_at: timestamptz nullable
    - revoked_at: timestamptz nullable

- user_master_keys
    - id: uuid
    - user_id: uuid
    - created_at: timestamptz

- user_master_key_wraps
    - id: uuid
    - user_master_key_id: uuid
    - passkey_id: uuid
    - key_wrap: bytea
    - created_at: timestamptz
    - revoked_at: timestamptz nullable

- webauthn_requests
    - id: uuid
    - token hash: bytea unique
    - kind: varchar (registration or authentication)
    - status: varchar (waiting or completed)
    - state: bytea
    - expires_at: timestamptz
    - created_at: timestamptz

- user_sessions
    - id: uuid
    - passkey_id: uuid
    - token_hash: bytea unique
    - created_at: timestamptz
    - expires_at: timestamptz
    - revoked_at: timestamptz nullable
    - last_seen_at: timestamptz






# vault related tables

- vaults
    - id: uuid
    - encrypted_name: bytea
    - name_encryption_vault_key_id: uuid
    - owner_user_id: uuid
    - current_vault_key_id: uuid
    - created_at: timestamptz
    - updated_at: timestamptz

- vault_keys
    - id: uuid
    - vault_id: uuid
    - created_at: timestamptz

- vault_key_wraps
    - id: uuid
    - vault_key_id: uuid
    - source_passkey_id: uuid nullable
    - source_user_master_key_id: uuid nullable
    - source_vault_key_id: uuid nullable
    - source_pbkdf_params: text nullable
    - key_wrap: bytea
    - created_at: timestamptz

- nodes
    - id: uuid
    - vault_id: uuid
    - encrypted_metadata: bytea (filename, etc.)
    - metadata_encryption_vault_key_id: uuid
    - current_revision_id: uuid
    - created_at: timestamptz
    - updated_at: timestamptz

- node_revisions
    - id: uuid
    - content_hash: bytea (hash of the content data)
    - node_id: uuid
    - serial_number: int
    - content_encryption_vault_key_id: uuid
    - created_at: timestamptz
