use std::env;

use orbital::asteroids::infrastructure::database::{
    connection::create_pool, migration::run_migrations,
};

#[derive(Debug, sqlx::FromRow)]
struct AsteroidRow {
    id: String,
    name: String,
    diameter_m: f64,
    potentially_hazardous: bool,
}

fn print_asteroids(asteroids: &[AsteroidRow]) {
    for asteroid in asteroids {
        println!(
            "{} | {} | {} m | hazardous: {}",
            asteroid.id, asteroid.name, asteroid.diameter_m, asteroid.potentially_hazardous
        );
    }
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL is required");
    let pool = create_pool(&database_url)
        .await
        .expect("Failed to connect to PostgreSQL");
    println!("Database connected");

    run_migrations(&pool)
        .await
        .expect("Failed to run migrations");
    println!("Migrations completed");

    let result: i32 = sqlx::query_scalar("SELECT 1")
        .fetch_one(&pool)
        .await
        .expect("Database query failed");
    println!("Query result: {result}");

    // Keep the fixtures visible to the example while ensuring they are never committed.
    let mut transaction = pool
        .begin()
        .await
        .expect("Failed to begin learning transaction");
    let fixtures = [
        ("learning-001", "Test Asteroid", 340.0_f64, true),
        ("learning-002", "Test Asteroid B", 150.0, false),
        ("learning-003", "Test Asteroid C", 490.0, true),
    ];

    for attempt in 1..=2 {
        let mut inserted_rows = 0;
        for (id, name, diameter_m, hazardous) in fixtures {
            let result = sqlx::query(
                "INSERT INTO asteroids (id, name, diameter_m, potentially_hazardous)
                 VALUES ($1, $2, $3, $4)
                 ON CONFLICT (id) DO NOTHING",
            )
            .bind(id)
            .bind(name)
            .bind(diameter_m)
            .bind(hazardous)
            .execute(&mut *transaction)
            .await
            .expect("Failed to insert asteroid");
            inserted_rows += result.rows_affected();
        }
        println!("Inserted rows (attempt {attempt}): {inserted_rows}");
    }

    let asteroids = sqlx::query_as::<_, AsteroidRow>(
        "SELECT id, name, diameter_m, potentially_hazardous
         FROM asteroids
         ORDER BY name, id",
    )
    .fetch_all(&mut *transaction)
    .await
    .expect("Failed to fetch asteroids");
    println!("All asteroids");
    print_asteroids(&asteroids);

    let min_diameter = 200.0_f64;
    let asteroids = sqlx::query_as::<_, AsteroidRow>(
        "SELECT id, name, diameter_m, potentially_hazardous
         FROM asteroids
         WHERE diameter_m > $1
         ORDER BY diameter_m, id",
    )
    .bind(min_diameter)
    .fetch_all(&mut *transaction)
    .await
    .expect("Failed to filter asteroids by diameter");
    println!("Asteroids above {min_diameter} m");
    print_asteroids(&asteroids);

    transaction
        .rollback()
        .await
        .expect("Failed to roll back learning transaction");
    pool.close().await;
}
