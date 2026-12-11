# Scientific validation

## Run locally

Start PostgreSQL and the API from the repository root:

```sh
docker compose up -d --wait
cargo run --bin orbital
```

Run the React dashboard in a separate terminal:

```sh
cd frontend
npm ci
npm run dev
```

Vite proxies `/api` to `http://127.0.0.1:3080` by default. Set `ORBITAL_API_URL` when the backend runs at another address. For a static deployment, serve `frontend/dist` and proxy `/api` on the same origin.

The dashboard uses records already stored in PostgreSQL. To collect an interval, run `cargo run --bin synchronize -- 2026-12-01 2026-12-08` with `NASA_API_KEY` and `DATABASE_URL` configured.

## Asteroid analytics

`GET /api/v1/asteroids/analytics?start_date=2026-12-01&end_date=2026-12-08` uses inclusive calendar dates in UTC. Diameter statistics count one observation per asteroid with an approach in the period. Velocity and miss distance count each matching approach. The Pearson coefficient pairs velocity and distance from the same event. Variance is population variance and percentiles use linear interpolation (Hyndman–Fan type 7). [NIST percentile reference](https://itl.nist.gov/div898/handbook/prc/section2/prc262.htm)

Empty distributions and undefined correlations use JSON `null`. Histogram bounds are lower-inclusive and upper-exclusive, with an open-ended final bin. The daily series contains dates with stored observations. Without a coverage record, a missing date is indistinguishable from a date that was never collected.

The API computes in `f64`. The dashboard rounds only for display. The reference check uses `abs(actual - expected) / max(1, abs(expected)) <= 1e-12` for the tested statistics. For the 44 observations collected on December 1–8, 2026, the diameter mean and 95th percentile matched PostgreSQL exactly at the returned precision. The normalized errors for diameter variance and Pearson correlation were below `1.2e-16` on that dataset. The calculation error is separate from the uncertainty of the measurements and the estimated diameters.

## Orbital propagation

With `ORBITAL_JPL_CONTACT` configured, `cargo run --example orbital_state -- 99942 0` retrieves full-precision elements for Apophis from the JPL Small-Body Database. The example reports the JPL solution ID, osculation epoch in Julian days TDB, and position and velocity in the heliocentric ecliptic J2000 frame. It uses elliptic two-body propagation with the solar gravitational parameter from DE440. [JPL SBDB](https://ssd-api.jpl.nasa.gov/doc/sbdb.html), [JPL astrodynamic parameters](https://ssd.jpl.nasa.gov/astro_par.html)

Unit tests cover an inclined circular orbit, periapsis and apoapsis against the vis-viva equation, and Kepler equation residuals near the parabolic limit. At the osculation epoch of JPL solution 220 for Apophis (JD 2461200.5 TDB), a comparison against Horizons geometric vectors gave a position difference of about 39.3 m and a speed-vector difference of about 9.26 µm/s. That measurement applies to this object, solution, epoch, and reference frame. The two-body model omits planetary perturbations and does not propagate observational covariance. [Horizons API](https://ssd-api.jpl.nasa.gov/doc/horizons.html)

## Remaining release criteria

| Area | Pending evidence |
| --- | --- |
| Orbital mechanics | Validate over multiple objects, epochs and close encounters with a per-use-case error budget. |
| Wildfire Monitor | Choose FIRMS products and regions, configure the MAP_KEY, and validate the spatial queries against known detections. |
| Exoplanet Hunter | Select a reference set of FITS light curves and validated transit candidates, with data-quality flags and ephemerides. |
| Machine Learning Engine | Define the prediction target, independent evaluation datasets, and acceptable precision, recall and uncertainty. |
| Advanced Data Engineering | Schedule ingestion, track collection coverage and provenance, and verify retry, recovery and backfill behavior. |
| Production Engineering | Publish the API contract, verify operational telemetry and set access and load requirements. |
| Scientific Frontend | Add catalog and filtering workflows beyond the current asteroid analytics dashboard. |
| Scientific Visualization 3D | Integrate the orbital state and validated coordinate transforms with an interactive viewer. |
| Cloud and deployment | Select a deployment target, configure a domain and secrets, and validate deployment, backups and restoration. |
