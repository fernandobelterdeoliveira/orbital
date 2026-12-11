# ADR-0001 — PostgreSQL for Data Persistence

## Status

Accepted

## Context

Orbital retrieves asteroid data directly from NASA NeoWs on each request. Historical analysis requires a local store that relates asteroid identities to their recorded close approaches. A single asteroid can have many close approaches, and each approach belongs to one asteroid.

## Decision

Use PostgreSQL as Orbital's primary relational database. Provision PostgreSQL 17 for local development with Docker Compose and manage the schema through version-controlled SQL migrations. The database stores asteroids by their external ID and records close approaches in a separate table. SQLx and repository interfaces will provide database access in later lessons.

## Alternatives considered

- **SQLite** simplifies local setup. PostgreSQL provides a shared database server for concurrent ingestion and dashboard queries.
- **MongoDB** offers a flexible document model. The initial data model benefits from foreign keys and SQL joins between asteroids and close approaches.
- **Direct NASA queries** require less infrastructure. Their results depend on upstream availability and leave Orbital without local historical records.

## Consequences

- Foreign keys and constraints protect the consistency of stored records. SQL supports historical queries, aggregate analysis, and transactional writes.
- Operating the database requires volume management, backups, migrations, and a synchronization process.
- The initial uniqueness rule collapses approaches for the same asteroid, calendar date, and orbiting body. A later schema can use the full approach timestamp.
- Each asteroid row holds its latest known state and one diameter estimate. The repository must update `updated_at` on writes. Raw source payloads, collection timestamps, provenance, uncertainty, and change history require later schema work.
