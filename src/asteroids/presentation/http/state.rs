use std::sync::Arc;

use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::application::use_cases::list_asteroids::ListAsteroids;
use crate::asteroids::application::use_cases::list_hazardous_asteroids::ListHazardousAsteroids;

pub(super) struct AppState<P: AsteroidProvider> {
    pub(super) list_asteroids: ListAsteroids<Arc<P>>,
    pub(super) list_hazardous_asteroids: ListHazardousAsteroids<Arc<P>>,
}

impl<P: AsteroidProvider> AppState<P> {
    pub(super) fn new(provider: P) -> Self {
        let provider = Arc::new(provider);

        Self {
            list_asteroids: ListAsteroids::new(Arc::clone(&provider)),
            list_hazardous_asteroids: ListHazardousAsteroids::new(provider),
        }
    }
}
