use crate::routes;
use dotenvy::dotenv;
use http::{header, HeaderValue, Method};
use reqwest::Client;
use sqlx::mysql::MySqlPoolOptions;
use tokio::sync::broadcast;
use std::env;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_governor::key_extractor::SmartIpKeyExtractor;
use tower_governor::{governor::GovernorConfigBuilder, GovernorLayer};
use tower_http::cors::CorsLayer;

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::Pool<sqlx::MySql>,
    pub http_client: Client,
    pub algo_base_url: String,
    pub scroll_tx: broadcast::Sender<String>,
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

    let http_client = Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .expect("stop it");

    // URL de base du service algo (Python). Configurable via env :
    // en prod (réseau Docker askeet-net) -> http://algo-askeet:8000
    // défaut local -> http://127.0.0.1:8000
    let algo_base_url =
        env::var("ALGO_BASE_URL").unwrap_or_else(|_| "http://127.0.0.1:8000".to_string());

    let (scroll_tx, _) = broadcast::channel::<String>(100);

    // Créer le state global
    let state = AppState {
        db,
        http_client,
        algo_base_url,
        scroll_tx,
    };

    // Charger les variables serveur
    let address = env::var("SERVER_ADDRESS").unwrap();
    let port = env::var("SERVER_PORT").unwrap();
    let server_addr = format!("{}:{}", address, port);

    // CORS

    let allowed_origin =
        env::var("FRONTEND_URL").unwrap_or_else(|_| "http://localhost:5173".to_string());

    let cors = CorsLayer::new()
        .allow_origin(allowed_origin.parse::<HeaderValue>().unwrap())
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .allow_credentials(true);
    // FIN CORS

    // Configuration du rate limiter : 5 req/s par IP, burst de 10
    let governor_conf = Arc::new(
        GovernorConfigBuilder::default()
            .per_millisecond(200)
            .burst_size(10)
            .key_extractor(SmartIpKeyExtractor)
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
        .layer(cors)
        .layer(GovernorLayer {
            config: governor_conf,
        });

    let listener = tokio::net::TcpListener::bind(&server_addr).await.unwrap();
    println!("Server running on {}", server_addr);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}
