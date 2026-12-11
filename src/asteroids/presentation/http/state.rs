use std::sync::Arc;

use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::application::use_cases::analyze_asteroids::AnalyzeAsteroids;
use crate::asteroids::application::use_cases::list_asteroids::ListAsteroids;
use crate::asteroids::application::use_cases::list_hazardous_asteroids::ListHazardousAsteroids;
use crate::asteroids::application::use_cases::search_asteroids::SearchAsteroids;

pub struct AppState<P: AsteroidProvider> {
    pub analyze_asteroids: AnalyzeAsteroids<P>,
    pub list_asteroids: ListAsteroids<P>,
    pub list_hazardous_asteroids: ListHazardousAsteroids<P>,
    pub search_asteroids: SearchAsteroids<P>,
}

pub type SharedState<P> = Arc<AppState<P>>;
