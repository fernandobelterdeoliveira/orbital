pub struct Asteroid {
    id: String,
    name: String,
    diameter_m: f64,
    potentially_hazardous: bool,
}

impl Asteroid {
    pub fn new(
        id: String,
        name: String,
        diameter_m: f64,
        potentially_hazardous: bool,
    ) -> Self{
        Self{
            id,
            name,
            diameter_m,
            potentially_hazardous,
        }
    }

    pub fn id(&self) -> &str{
        &self.id
    }
    pub fn name(&self) -> &str{
        &self.name
    }

    pub fn diameter_m(&self) -> f64{
        self.diameter_m
    }

    pub fn potentially_hazardous(&self) -> bool{
        self.potentially_hazardous
    }
}