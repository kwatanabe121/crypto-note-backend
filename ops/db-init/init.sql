\getenv api_password API_DB_PASSWORD \getenv db_name PGDATABASE

SET password_encryption = 'scram-sha-256';

CREATE ROLE minobox_api LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD:'api_password';

GRANT CONNECT ON DATABASE:"db_name" TO minobox_api;

-- このDBをminobox専用で使う前提。
-- PUBLIC経由でのスキーマ内オブジェクト作成を禁止する。
REVOKE CREATE ON SCHEMA public FROM PUBLIC;

GRANT USAGE ON SCHEMA public TO minobox_api;

-- すでに存在するテーブルへの権限
GRANT
SELECT, INSERT,
UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO minobox_api;

GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO minobox_api;

-- 今後minobox_adminが作成するテーブルへの権限
ALTER DEFAULT PRIVILEGES FOR ROLE minobox_admin IN SCHEMA public
GRANT
SELECT, INSERT,
UPDATE, DELETE ON TABLES TO minobox_api;

ALTER DEFAULT PRIVILEGES FOR ROLE minobox_admin IN SCHEMA public
GRANT USAGE ON SEQUENCES TO minobox_api;

SELECT
    rolname,
    rolcanlogin,
    rolcreatedb,
    rolcreaterole
FROM pg_roles
WHERE
    rolname = 'minobox_api';