CREATE TABLE close_approaches (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    asteroid_id TEXT NOT NULL,
    approach_date DATE NOT NULL,
    velocity_kmh DOUBLE PRECISION NOT NULL,
    miss_distance_km DOUBLE PRECISION NOT NULL,
    orbiting_body TEXT NOT NULL,

    CONSTRAINT fk_asteroid FOREIGN KEY (asteroid_id)
        REFERENCES asteroids (id) ON DELETE CASCADE,
    CONSTRAINT valid_velocity CHECK (
        velocity_kmh >= 0
        AND velocity_kmh < 'Infinity'::DOUBLE PRECISION
    ),
    CONSTRAINT valid_distance CHECK (
        miss_distance_km >= 0
        AND miss_distance_km < 'Infinity'::DOUBLE PRECISION
    ),
    CONSTRAINT valid_orbiting_body CHECK (LENGTH(TRIM(orbiting_body)) > 0),
    CONSTRAINT unique_approach UNIQUE (asteroid_id, approach_date, orbiting_body)
);

CREATE INDEX idx_approaches_date ON close_approaches (approach_date);
CREATE INDEX idx_approaches_distance ON close_approaches (miss_distance_km);
