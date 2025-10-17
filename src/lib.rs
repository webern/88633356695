use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Movie {
    pub id: String,
    pub name: String,
    pub year: u16,
    pub was_good: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostMovie {
    pub name: String,
    pub year: u16,
    pub was_good: bool,
}

#[derive(Debug, Clone)]
pub struct Database(Arc<RwLock<HashMap<String, Movie>>>);

impl Database {
    pub fn new() -> Self {
        // Pretend like the database has data in it by seeding it here.
        let mut db = HashMap::new();
        db.insert(
            "nm0".to_string(),
            Movie {
                id: "nm0".to_string(),
                name: "Finding Nemo".to_string(),
                year: 1995,
                was_good: true,
            },
        );
        db.insert(
            "st4".to_string(),
            Movie {
                id: "st4".to_string(),
                name: "Star Trek 4".to_string(),
                year: 1997,
                was_good: false,
            },
        );
        Self(Arc::new(RwLock::new(db)))
    }

    pub async fn get(&self, id: impl AsRef<str>) -> Option<Movie> {
        let lock = self.0.read().await;
        lock.get(id.as_ref()).cloned()
    }

    pub async fn insert(&self, id: impl Into<String>, movie: Movie) {
        let mut lock = self.0.write().await;
        lock.insert(id.into(), movie);
    }
}
