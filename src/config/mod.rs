use dotenvy::dotenv;
use sqlx::mysql::MySqlPoolOptions;
use std::env;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_governor::{governor::GovernorConfigBuilder, GovernorLayer};
use crate::routes;

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::Pool<sqlx::MySql>,
}

#[tokio::main]
pub async fn main() {
    dotenv().ok();

    // Charger la DATABASE_URL
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL non trouvé");

    // Créer le pool SQLx
    let db = MySqlPoolOptions::new()
        .connect(&database_url)
        .await
        .expect("Impossible de se connecter à MySQL");

    // Créer le state global
    let state = AppState { db };

    // Charger les variables serveur
    let address = env::var("SERVER_ADDRESS").unwrap();
    let port = env::var("SERVER_PORT").unwrap();
    let server_addr = format!("{}:{}", address, port);

    // Configuration du rate limiter : 5 req/s par IP, burst de 10
    let governor_conf = Arc::new(
        GovernorConfigBuilder::default()
            .per_second(5)
            .burst_size(10)
            .finish()
            .unwrap(),
    );

    // Tâche de fond : nettoyer périodiquement les IPs inactives
    // (sinon la HashMap interne grossit indéfiniment)
    let governor_limiter = governor_conf.limiter().clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            governor_limiter.retain_recent();
        }
    });

    // Construire le routeur avec le state + le layer
    let app = routes::create_router()
        .with_state(state)
        .layer(GovernorLayer { config: governor_conf });


    let listener = tokio::net::TcpListener::bind(&server_addr).await.unwrap();
    println!("Server running on {}", server_addr);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}
