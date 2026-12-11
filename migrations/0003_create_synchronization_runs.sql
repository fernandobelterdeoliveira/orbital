CREATE TABLE synchronization_runs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    source TEXT NOT NULL CHECK (LENGTH(TRIM(source)) > 0),
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    started_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    finished_at TIMESTAMPTZ,
    fetched BIGINT,
    persisted BIGINT,
    failed BIGINT,
    error_code TEXT,
    CHECK (start_date <= end_date),
    CHECK (finished_at IS NULL OR started_at <= finished_at),
    CHECK (
        (finished_at IS NULL AND fetched IS NULL AND persisted IS NULL AND failed IS NULL AND error_code IS NULL)
        OR
        (finished_at IS NOT NULL AND fetched IS NULL AND persisted IS NULL AND failed IS NULL AND error_code IS NOT NULL)
        OR
        (finished_at IS NOT NULL AND fetched IS NOT NULL AND persisted IS NOT NULL AND failed IS NOT NULL
         AND error_code IS NULL AND fetched >= 0 AND persisted >= 0 AND failed >= 0 AND persisted = fetched - failed)
    )
);

CREATE INDEX idx_synchronization_runs_source_started ON synchronization_runs (source, started_at DESC, id DESC);
