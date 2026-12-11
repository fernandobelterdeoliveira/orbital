-- Run this exercise in a scratch database after the schema has been migrated.
BEGIN;

INSERT INTO asteroids (id, name, diameter_m, potentially_hazardous)
VALUES
    ('001', 'Asteroid A', 340, TRUE),
    ('002', 'Asteroid B', 150, FALSE),
    ('003', 'Asteroid C', 490, TRUE);

SELECT * FROM asteroids;

SELECT * FROM asteroids
WHERE potentially_hazardous;

SELECT * FROM asteroids
WHERE diameter_m > 200;

SELECT * FROM asteroids
ORDER BY diameter_m ASC, id ASC;

SELECT COUNT(*) AS asteroid_count
FROM asteroids;

SELECT AVG(diameter_m) AS average_diameter_m
FROM asteroids;

ROLLBACK;
