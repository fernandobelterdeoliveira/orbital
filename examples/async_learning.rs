use std::time::Instant;

use tokio::time::{Duration, sleep};

async fn fetch_asteroids() -> String {
    sleep(Duration::from_secs(2)).await;
    String::from("Asteroids received")
}

async fn fetch_wildfires() -> String {
    sleep(Duration::from_secs(3)).await;
    String::from("Wildfires received")
}

async fn fetch_exoplanets() -> String {
    sleep(Duration::from_secs(4)).await;
    String::from("Exoplanets received")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let asteroids = fetch_asteroids().await;
    let wildfires = fetch_wildfires().await;
    let exoplanets = fetch_exoplanets().await;
    let sequential = start.elapsed();
    println!("Sequential ({sequential:.2?})\n{asteroids}\n{wildfires}\n{exoplanets}");

    let start = Instant::now();
    let (asteroids, wildfires, exoplanets) =
        tokio::join!(fetch_asteroids(), fetch_wildfires(), fetch_exoplanets());
    let concurrent = start.elapsed();
    println!("\nConcurrent ({concurrent:.2?})\n{asteroids}\n{wildfires}\n{exoplanets}");

    let speedup = sequential.as_secs_f64() / concurrent.as_secs_f64();
    let reduction = (1.0 - 1.0 / speedup) * 100.0;
    println!("\nTime reduction: {reduction:.1}%");
    println!("Speedup: {speedup:.2}x");
}
