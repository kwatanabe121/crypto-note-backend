CREATE TABLE "users" (
    "id" UUID NOT NULL,
    "email" VARCHAR(255) NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE UNIQUE INDEX "index_users_by_email" ON "users" ("email");

CREATE TABLE "notes" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL REFERENCES "users" ("id"),
    "body" BYTEA NOT NULL,
    "encryption_version" INTEGER NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_notes_by_user_id" ON "notes" ("user_id");

CREATE TABLE "devices" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL REFERENCES "users" ("id"),
    "name" VARCHAR(100) NOT NULL,
    "credential_id" BYTEA NOT NULL,
    "public_key" BYTEA NOT NULL,
    "sign_count" BIGINT NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "last_used_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id")
);

CREATE INDEX "index_devices_by_user_id" ON "devices" ("user_id");