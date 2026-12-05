use tower_http;

#[derive(Clone)]
pub struct AxumAppState {
    // pub database: ana::database::Database,
}

pub type CustomTraceLayer = tower_http::trace::TraceLayer<
    tower_http::classify::SharedClassifier<
        tower_http::classify::ServerErrorsAsFailures,
    >,
    tower_http::trace::DefaultMakeSpan,
    tower_http::trace::DefaultOnRequest,
    tower_http::trace::DefaultOnResponse,
>;

pub fn build_trace_layer() -> CustomTraceLayer {
    tower_http::trace::TraceLayer::new_for_http()
        // Customize the span name (defaults to "request")
        .make_span_with(tower_http::trace::DefaultMakeSpan::new())
        // Log request details
        .on_request(
            tower_http::trace::DefaultOnRequest::new()
                .level(tracing::Level::INFO),
        )
        // Log response details with duration
        .on_response(
            tower_http::trace::DefaultOnResponse::new()
                .level(tracing::Level::INFO),
        )
}

pub async fn build_axum_app_state() -> AxumAppState {
    // let db_url = std::env::var("ANA_DB_URL").unwrap();
    // let database = ana::database::Database::new(&db_url, 2).await;
    // tracing::info!("database connection was stablished");

    AxumAppState {}
}

pub async fn controller_ping() -> &'static str {
    tracing::info!("ponging");
    "pong"
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct SignupRequest;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct SignupResponse;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct GeneralAPIErroResponse;

type SignupPostControllerResult = Result<
    (axum::http::StatusCode, axum::response::Json<SignupResponse>),
    (
        axum::http::StatusCode,
        axum::response::Json<GeneralAPIErroResponse>,
    ),
>;

#[axum::debug_handler]
pub async fn signup_post_controller(
    axum::extract::State(state): axum::extract::State<AxumAppState>,
    axum::extract::Json(payload): axum::extract::Json<SignupRequest>,
) -> SignupPostControllerResult {
    Ok((
        axum::http::StatusCode::OK,
        axum::response::Json(SignupResponse {}),
    ))
}

pub fn build_axum_app(
    state: AxumAppState,
    trace_layer: CustomTraceLayer,
) -> axum::Router {
    // build our application with a single route
    axum::Router::new()
        .route("/ping", axum::routing::get(controller_ping))
        .route("/signup", axum::routing::post(signup_post_controller))
        .with_state(state)
        .layer(trace_layer)
}

pub fn setup_tracing() {
    //let subscriber_builder = tracing_subscriber::fmt()
    //    .with_env_filter(tracing_subscriber::EnvFilter::from_default_env());

    // subscriber_builder.pretty().init();
    // sub_builder.json().init();
    let subscriber = tracing_subscriber::fmt()
        // Use a more compact, abbreviated log format
        .compact()
        // Display source code file paths
        .with_file(true)
        // Display source code line numbers
        .with_line_number(true)
        // Display the thread ID an event was recorded on
        .with_thread_ids(true)
        // Don't display the event's target (module path)
        .with_target(false)
        // Build the subscriber
        .finish();
    match tracing::subscriber::set_global_default(subscriber) {
        Err(e) => println!("error while setting up tracing subscriber: {}", e),
        Ok(_) => (),
    };
}

#[tokio::main]
async fn main() {
    let state = build_axum_app_state().await;
    let trace_layer = build_trace_layer();
    let app = build_axum_app(state, trace_layer);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await;
}
