#![allow(deprecated)]
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use axum_challenge::{Database, Movie, PostMovie};
use rand::Rng;
use std::fmt::{Display, Formatter};
use tokio::net::TcpListener;

// Create Axum server with the following endpoints:
// 1. GET /movie/{id} - This should return back a movie given the id
// 2. POST /movie - this should save movie in a DB (HashMap<String, Movie>). This movie will be
// sent via a JSON payload.

// As a bonus: implement a caching layer so we don't need to make expensive "DB" lookups, etc.

#[tokio::main]
async fn main() {
    let db = Database::new();

    // Build our application with a single route
    let app = Router::new()
        .route("/movie/{id}", get(get_movie))
        .route("/movie", post(post_movie))
        .with_state(db);

    // Set up the TCP listener
    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();

    // Serve the application
    axum::serve(listener, app).await.unwrap();
}

async fn get_movie(
    State(state): State<Database>,
    Path(movie_id): Path<String>,
) -> Result<Json<Movie>, NotFoundError> {
    match state.get(&movie_id).await {
        None => Err(NotFoundError::new("movie", movie_id)),
        Some(movie) => Ok(Json(movie)),
    }
}

async fn post_movie(State(state): State<Database>, Json(payload): Json<PostMovie>) -> StatusCode {
    let id = {
        let mut rng = rand::thread_rng();
        let random_number = rng.gen_range(10000..99999);
        random_number.to_string()
    };

    let movie = Movie {
        id: id.clone(),
        name: payload.name,
        year: payload.year,
        was_good: payload.was_good,
    };
    println!("move id {id} created");
    state.insert(id, movie).await;
    StatusCode::CREATED
}

// Custom error type for resource not found
#[derive(Debug, Clone)]
struct NotFoundError {
    resource_type: String,
    resource_id: String,
}

impl NotFoundError {
    pub fn new(resource_type: impl Into<String>, resource_id: impl Into<String>) -> Self {
        Self {
            resource_type: resource_type.into(),
            resource_id: resource_id.into(),
        }
    }
}

impl IntoResponse for NotFoundError {
    fn into_response(self) -> axum::response::Response {
        (StatusCode::NOT_FOUND, format!("{self}")).into_response()
    }
}

impl Display for NotFoundError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Resource of type {} and id {} not found",
            self.resource_type, self.resource_id
        )
    }
}

impl std::error::Error for NotFoundError {}
