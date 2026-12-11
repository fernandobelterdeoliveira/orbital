# Orbital Terminal

## Run

Start the local PostgreSQL instance and open the terminal from the repository root.

```sh
docker compose up -d --wait
cargo run --bin orbital_terminal -- 2026-12-01 2026-12-08
```

Omit dates to follow the seven calendar dates ending at the latest approach date stored in PostgreSQL. A database without approaches falls back to the current UTC date. A fixed pair of dates disables following. The table defaults to newest approach first. Add `--snapshot` to render a fixed, 120×34 frame to standard output without using an interactive terminal. Add `--color` when launching in a terminal that inherits `NO_COLOR` and you want the color palette. The wide layout follows the visual reference with a large plot, a narrow column of telemetry and a compact table. A smaller window stacks the plot and table.

| Key | Action |
| --- | --- |
| `1`, `2`, Tab | Overview and full approaches table |
| Up, Down, Page Up, Page Down | Select an approach |
| `/`, Delete | Search the current window by object name or ID, or clear the search |
| `h`, `s` | Filter potentially hazardous asteroids and cycle sorting |
| `n`, `[`, `]`, `r` | Follow the most recent window, move the fixed date window and refresh local data |
| Space, `+`, `-`, `p`, `0` | Pause, change simulation speed, switch projection and restart the simulated clock |
| Enter, `d` | Show the selected object's stored approach and try its SBDB orbit, or return to the synthetic example |
| `q`, Esc, Ctrl+C | Exit |

`ORBITAL_TERMINAL_REFRESH_SECONDS` sets the local refresh interval. The default is 15 seconds. The terminal uses the configured `DATABASE_URL` and does not need `NASA_API_KEY`.

Enter sends a manual JPL request when `ORBITAL_JPL_CONTACT` is set to a valid contact address or URL. The address is included in the application-specific User-Agent. The worker makes one request at a time, caches successful responses in memory for 24 hours and waits at least 60 seconds before a new remote request following an error. A pending or unavailable orbit leaves the selected object's stored distance, velocity and date visible without drawing a synthetic replacement. Simulating an orbit and refreshing PostgreSQL do not issue JPL requests. [JPL SSD fair use policy](https://ssd-api.jpl.nasa.gov/doc/)

## Requirements and architecture

- The UI uses a 50 ms input and render tick. It renders on state changes and on animation frames while the orbital plot is visible. Ratatui diffs successive buffers. [Ratatui rendering architecture](https://ratatui.rs/concepts/rendering/)
- The UI owns selection, sort order, timeline and highlights. A watch channel carries the latest requested date range to the PostgreSQL worker. Bounded channels carry results back. The UI discards responses for a different range. Closing the terminal cancels workers and restores the console.
- A table highlight compares the same asteroid, date and orbiting body across two successful reads of the same period. It expires after three seconds. Increases and decreases encode direction only. An initial read does not make every record a new event.
- `PREDICTED` identifies stored NeoWs approaches. `COMPUTED` identifies totals derived from those records. `SIMULATED` identifies the two-body projection, including when the initial orbital elements represent a real JPL solution. At 1× one simulated revolution takes 25 seconds of wall time. `OBSERVED` is reserved for source data that actually supports that classification.
- The orbital view shows the Sun in amber, the approximate Earth track in cyan and the target in red. Earth represents the Earth–Moon barycenter from the JPL 1800–2050 approximation. The demonstration starts at J2000, and a loaded SBDB orbit starts at the solution epoch. Both markers advance on the same JDTDB clock. A combined marker means the two symbols project into one terminal cell. [JPL planetary position approximation](https://ssd.jpl.nasa.gov/planets/approx_pos.html)

## Scientific data audit

| Field | Available representation | Limitation |
| --- | --- | --- |
| Asteroid diameter | Mean of source minimum and maximum in metres | The original bounds and their precision cannot be reconstructed from the stored mean. |
| Approach date | Source calendar date stored as PostgreSQL `DATE` | The full epoch, time scale, and timestamp are absent from the persisted model. |
| Approach identity | Asteroid ID, date and orbiting body | Two events for the same object and body on the same calendar date share an identity. |
| Velocity and miss distance | Numeric km/h and km | The storage loses the original decimal strings and does not archive the source payload. |
| Ingestion time | Source, inclusive batch window, start and finish times, and counts or an error code in `synchronization_runs` | Applies to new attempts. The latest overlapping attempt does not prove coverage of the entire displayed window. The terminal reports its last database read separately. |
| JPL orbital solution | Full-precision input strings, uncertainty where supplied, solution ID and JDTDB epoch in memory | The plotted state is a two-body solution. An input standard deviation is not a propagated position uncertainty. |

The sparkline shows at most the last 60 calendar dates in the selected window. Missing local records plot as zero records in the database. A zero does not establish source coverage. The orbital pane starts with a declared synthetic ellipse to keep the UI usable while the external source is disabled. Numerical validation of the model and its limitations are recorded in [scientific validation](scientific-validation.md).

## Verification and scope

Run `cargo test --lib terminal` for state transition, animation and Ratatui TestBackend tests. Run the `--snapshot` command against a populated PostgreSQL instance to verify the data path with no TTY. The full-width layout is most useful at 120×34 or larger.

The next increments are durable source payloads and coverage aggregation, additional CAD/Horizons/Sentry clients, Earth and exoplanet views, persisted preferences, benchmarks and MCP tools. The terminal displays source statuses only when there is telemetry to support them.
