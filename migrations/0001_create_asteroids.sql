CREATE TABLE asteroids (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    diameter_m DOUBLE PRECISION NOT NULL,
    potentially_hazardous BOOLEAN NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT valid_asteroid_id CHECK (LENGTH(TRIM(id)) > 0),
    CONSTRAINT valid_asteroid_name CHECK (LENGTH(TRIM(name)) > 0),
    CONSTRAINT valid_diameter CHECK (
        diameter_m > 0
        AND diameter_m < 'Infinity'::DOUBLE PRECISION
    )
);
