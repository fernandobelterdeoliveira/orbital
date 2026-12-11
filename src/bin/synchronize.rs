use std::{env, process::ExitCode};

use chrono::NaiveDate;
use orbital::asteroids::application::use_cases::synchronize_asteroids::SynchronizeAsteroids;
use orbital::asteroids::domain::value_objects::date_range::DateRange;
use orbital::asteroids::infrastructure::database::{
    connection::create_pool, migration::run_migrations,
    synchronization_history::SynchronizationHistory,
};
use orbital::asteroids::infrastructure::providers::nasa_asteroid_provider::NasaAsteroidProvider;
use orbital::asteroids::infrastructure::repositories::postgres_asteroid_repository::PostgresAsteroidRepository;

#[tokio::main]
async fn main() -> ExitCode {
    dotenvy::dotenv().ok();

    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    let [_, start, end] = args.as_slice() else {
        return Err("Usage: synchronize <start_date> <end_date>".into());
    };
    let start = NaiveDate::parse_from_str(start, "%Y-%m-%d")
        .map_err(|_| "Invalid start date; expected YYYY-MM-DD")?;
    let end = NaiveDate::parse_from_str(end, "%Y-%m-%d")
        .map_err(|_| "Invalid end date; expected YYYY-MM-DD")?;
    let range = DateRange::new(start, end).map_err(|_| "Start date must not be after end date")?;
    let batches = range
        .split(NasaAsteroidProvider::MAX_INCLUSIVE_DAYS)
        .map_err(|_| "Could not split the synchronization period")?;

    let database_url = env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is required")?;
    let api_key = env::var("NASA_API_KEY").map_err(|_| "NASA_API_KEY is required")?;
    let provider = NasaAsteroidProvider::new(api_key)
        .map_err(|error| format!("NASA provider initialization failed: {error:?}"))?;
    let pool = create_pool(&database_url)
        .await
        .map_err(|_| "Database connection failed")?;
    run_migrations(&pool)
        .await
        .map_err(|error| format!("Migrations failed: {error}"))?;
    let use_case =
        SynchronizeAsteroids::new(provider, PostgresAsteroidRepository::new(pool.clone()));
    let history = SynchronizationHistory::new(pool.clone());
    let mut failed = 0;

    for batch in batches {
        let id = history
            .begin_nasa(&batch)
            .await
            .map_err(|error| format!("Could not record synchronization start: {error}"))?;
        let result = use_case.execute(&batch).await;
        history.finish(id, &result).await.map_err(|error| {
            format!("Could not record the outcome for synchronization {id}: {error}")
        })?;
        let result = result.map_err(|error| {
            format!(
                "Synchronization failed for {} to {}: {error:?}",
                batch.start(),
                batch.end()
            )
        })?;
        println!("{result:#?}");
        failed += result.failed;
    }

    pool.close().await;
    if failed > 0 {
        return Err(format!(
            "Synchronization completed with {failed} failed writes"
        ));
    }
    Ok(())
}
