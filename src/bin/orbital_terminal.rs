use std::{env, error::Error, io::IsTerminal, time::Duration};

use chrono::NaiveDate;
use orbital::asteroids::domain::value_objects::date_range::DateRange;
use orbital::asteroids::infrastructure::{
    database::{connection::create_pool, migration::run_migrations},
    providers::jpl_orbit_provider::JplOrbitProvider,
};
use orbital::terminal::WindowRequest;

const USAGE: &str = "Uso: orbital_terminal [--snapshot | --color] [data-inicial data-final]\nDatas em YYYY-MM-DD. Sem datas, acompanha a semana dos registros mais recentes no banco.";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().ok();
    let args: Vec<_> = env::args().skip(1).collect();
    if args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--help" | "-h"))
    {
        println!("{USAGE}");
        return Ok(());
    }
    let snapshot = args.iter().any(|arg| arg == "--snapshot");
    let color = args.iter().any(|arg| arg == "--color");
    if snapshot && color {
        return Err(USAGE.into());
    }
    let dates: Vec<_> = args
        .iter()
        .filter(|arg| !matches!(arg.as_str(), "--snapshot" | "--color"))
        .collect();
    let request = match dates.as_slice() {
        [] => WindowRequest::Recent,
        [start, end] => WindowRequest::Fixed(
            DateRange::new(start.parse::<NaiveDate>()?, end.parse::<NaiveDate>()?)
                .map_err(|_| "A data inicial deve preceder ou coincidir com a final.")?,
        ),
        _ => return Err(USAGE.into()),
    };
    if !snapshot && !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
        return Err(
            "A interface interativa precisa de um TTY. Use --snapshot para saída em texto.".into(),
        );
    }
    let refresh_seconds = match env::var("ORBITAL_TERMINAL_REFRESH_SECONDS") {
        Ok(value) => value.parse::<u64>()?,
        Err(env::VarError::NotPresent) => 15,
        Err(error) => return Err(error.into()),
    };
    let database_url = env::var("DATABASE_URL").map_err(|_| "Configure DATABASE_URL.")?;
    let pool = create_pool(&database_url).await?;
    run_migrations(&pool).await?;
    if snapshot {
        print!(
            "{}",
            orbital::terminal::snapshot(pool.clone(), request).await?
        );
    } else {
        if color {
            crossterm::style::force_color_output(true);
        }
        let jpl = env::var("ORBITAL_JPL_CONTACT")
            .ok()
            .filter(|contact| !contact.trim().is_empty())
            .map(|contact| JplOrbitProvider::new(&contact))
            .transpose()
            .map_err(|_| "Configuração inválida para ORBITAL_JPL_CONTACT.")?;
        orbital::terminal::run(
            pool.clone(),
            request,
            Duration::from_secs(refresh_seconds),
            jpl,
        )
        .await?;
    }
    pool.close().await;
    Ok(())
}
