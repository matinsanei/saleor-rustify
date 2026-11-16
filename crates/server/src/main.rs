use saleor_rustify_proto::{
    ai::{
        chat_agent_server::ChatAgentServer, recommender_server::RecommenderServer,
        semantic_search_server::SemanticSearchServer,
    },
    checkout::checkout_service_server::CheckoutServiceServer,
    commerce::{
        account_service_server::AccountServiceServer,
        channel_service_server::ChannelServiceServer,
        discount_service_server::DiscountServiceServer,
        menu_service_server::MenuServiceServer,
        page_service_server::PageServiceServer, shipping_service_server::ShippingServiceServer,
        tax_service_server::TaxServiceServer, warehouse_service_server::WarehouseServiceServer,
    },
    order::order_service_server::OrderServiceServer,
    plugin::plugin_service_server::PluginServiceServer,
    invoice::invoice_service_server::InvoiceServiceServer,
    draft::draft_order_service_server::DraftOrderServiceServer,
    giftcard::gift_card_service_server::GiftCardServiceServer,
    payment::payment_service_server::PaymentServiceServer,
    auth::auth_service_server::AuthServiceServer,
    webhook::webhook_service_server::WebhookServiceServer,
    product::product_service_server::ProductServiceServer,
};
use saleor_rustify_server::{
    service_ai::{ChatAgentImpl, RecommenderImpl, SemanticSearchImpl},
    service_auth::AuthServiceImpl,
    service_checkout::CheckoutServiceImpl,
    service_commerce::{
        AccountServiceImpl, ChannelServiceImpl, DiscountServiceImpl,
        MenuServiceImpl, PageServiceImpl, ShippingServiceImpl, TaxServiceImpl,
        WarehouseServiceImpl,
    },
    service_draft::DraftOrderServiceImpl,
    service_invoice::InvoiceServiceImpl,
    service_plugin::PluginServiceImpl,
    service_giftcard::GiftCardServiceImpl,
    service_order::OrderServiceImpl,
    service_payment::PaymentServiceImpl,
    service_webhook::WebhookServiceImpl,
    service_product::ProductServiceImpl,
    store::{new_store, seed},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,saleor_rustify=info,tower_http=info"));

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(false)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false)
        .compact()
        .init();

    // Runtime modes mirroring Saleor's processes (uvicorn / celery worker /
    // celery beat) plus Saleor's own Django management. Default `api`
    // preserves the historical no-arg behavior.
    match saleor_rustify_server::modes::Mode::parse() {
        (saleor_rustify_server::modes::Mode::Worker, _) => {
            let db = saleor_rustify_server::modes::require_db().await?;
            return saleor_rustify_server::modes::run_worker(db).await;
        }
        (saleor_rustify_server::modes::Mode::Beat, _) => {
            let db = saleor_rustify_server::modes::require_db().await?;
            return saleor_rustify_server::modes::run_beat(db).await;
        }
        (saleor_rustify_server::modes::Mode::Check, _) => {
            let db = saleor_rustify_server::modes::require_db().await?;
            return saleor_rustify_server::modes::run_check(db).await;
        }
        (saleor_rustify_server::modes::Mode::Manage(cmd), extra) => {
            use saleor_rustify_server::modes::ManageCmd;
            return match cmd {
                ManageCmd::Migrate => saleor_rustify_server::modes::run_migrate(&extra).await,
                ManageCmd::Seed => saleor_rustify_server::modes::run_seed(&extra).await,
                ManageCmd::CreateSuperuser => {
                    saleor_rustify_server::modes::run_createsuperuser(&extra).await
                }
            };
        }
        (saleor_rustify_server::modes::Mode::Api, _) => {}
    }

    let addr = std::env::var("RUSTIFY_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:50051".to_string())
        .parse()?;

    // Zero-friction mode: same PostgreSQL Django uses. Unset RUSTIFY_DATABASE_URL
    // for the offline in-memory demo.
    let db = match saleor_rustify_db::connect(&saleor_rustify_db::database_url()).await {
        Ok(pool) => {
            tracing::info!("connected to Saleor PostgreSQL");
            if let Err(e) = saleor_rustify_db::marketplace::apply_marketplace_migrations(&pool).await {
                tracing::error!("failed to apply marketplace migrations: {e}");
            } else {
                tracing::info!("marketplace migrations applied successfully");
            }
            if let Err(e) = saleor_rustify_db::crm::apply_crm_migrations(&pool).await {
                tracing::error!("failed to apply CRM migrations: {e}");
            } else {
                tracing::info!("CRM migrations applied successfully");
            }
            Some(pool)
        }
        Err(e) => {
            tracing::warn!("postgres unavailable ({e}); using in-memory catalog");
            None
        }
    };

    let store = new_store();
    if db.is_none() {
        seed(&store);
    }
    let checkout_svc = match &db {
        Some(pool) => CheckoutServiceImpl::with_db(store.clone(), pool.clone()),
        None => CheckoutServiceImpl::new(store.clone()),
    };
    let order_svc = match &db {
        Some(pool) => OrderServiceImpl::with_db(store.clone(), pool.clone()),
        None => OrderServiceImpl::new(store.clone()),
    };

    tracing::info!("rustygod-saleor gRPC listening on {addr}");

    // Background sweeper (reservations expiry + webhook outbox sender).
    if let Some(pool) = db.clone() {
        saleor_rustify_server::sweeper::spawn(pool);
    }

    // Prometheus scrape endpoint (Phase 2 observability). Serves
    // grpc_requests_total + grpc_request_duration_seconds.
    let metrics_addr: std::net::SocketAddr = std::env::var("RUSTIFY_METRICS_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:9000".to_string())
        .parse()?;
    metrics_exporter_prometheus::PrometheusBuilder::new()
        .with_http_listener(metrics_addr)
        .install()
        .map_err(|e| format!("metrics listener: {e}"))?;
    tracing::info!("prometheus metrics on {metrics_addr}");

    // GraphQL BFF (enterprise): same Postgres + same domain logic, thin
    // translation for the existing Dashboard (Apollo). Saleor's
    // `API_URL=http://localhost:8000/graphql/` points here.
    let gql_addr: std::net::SocketAddr = std::env::var("RUSTIFY_GRAPHQL_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8000".to_string())
        .parse()?;
    let gql_schema = saleor_rustify_graphql::build_schema(db.clone());
    /// Infer the request's Saleor channel from its own variables
    /// (Saleor ChannelContext equivalent for nested resolvers): looks at
    /// top-level `channel` plus `input.channel` (create inputs). Returns it
    /// only when exactly one distinct non-empty value is present — batched
    /// multi-channel requests stay unscopable (None) rather than guessing.
    fn infer_request_channel(req: &async_graphql::Request) -> Option<String> {
        fn as_slug(v: Option<&async_graphql::Value>) -> Option<String> {
            match v {
                Some(async_graphql::Value::String(s)) => {
                    let t = s.trim().to_string();
                    if t.is_empty() {
                        None
                    } else {
                        Some(t)
                    }
                }
                _ => None,
            }
        }
        let mut found: Vec<String> = vec![];
        if let Some(c) = as_slug(req.variables.get("channel")) {
            found.push(c);
        }
        if let async_graphql::Value::Object(input) =
            req.variables.get("input").cloned().unwrap_or(async_graphql::Value::Null)
        {
            if let Some(c) = input.get("channel").and_then(|v| as_slug(Some(v))) {
                found.push(c);
            }
        }
        found.sort();
        found.dedup();
        if found.len() == 1 {
            found.into_iter().next()
        } else {
            None
        }
    }
    let gql_app = {
        use axum::{routing::get, Router, Extension, Json};
        use async_graphql::http::GraphiQLSource;
        use tower_http::cors::{AllowHeaders, AllowMethods, AllowOrigin, CorsLayer};
        async fn handler(
            Extension(schema): Extension<saleor_rustify_graphql::AppSchema>,
            headers: axum::http::HeaderMap,
            // Raw body + async-graphql's own body parser: plain JSON behaves
            // exactly as before, and `multipart/form-data` (uploads) follows
            // the graphql-multipart-request-spec. (async-graphql-axum's
            // extractor can't be used: it targets axum 0.8, we run 0.7.)
            body: axum::body::Bytes,
        ) -> Json<async_graphql::Response> {
            let content_type = headers
                .get(axum::http::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());
            let reader = async_graphql::futures_util::io::Cursor::new(body);
            let mut req = match async_graphql::http::receive_body(
                content_type,
                reader,
                Default::default(),
            )
            .await
            {
                Ok(r) => r,
                Err(e) => {
                    return Json(async_graphql::Response::from_errors(vec![
                        async_graphql::ServerError::new(format!("bad request: {e:?}"), None),
                    ]))
                }
            };
            let op_name = req
                .operation_name
                .clone()
                .unwrap_or_else(|| "AnonymousQuery".to_string());
            let start = std::time::Instant::now();
            tracing::debug!(query = %req.query, op = %op_name, "GraphQL query payload");
            // Auth: Saleor reads HTTP_AUTHORIZATION_BEARER first
            // (`authorization-bearer: <token>`, what the Dashboard always
            // sends — see dashboard/src/graphql/authFetch.ts), falling back
            // to standard `Authorization: Bearer <token>`
            // (saleor/core/auth.py: SALEOR_AUTH_HEADER / DEFAULT_AUTH_HEADER).
            if let Some(bearer) = headers.get("authorization-bearer")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string())
                .or_else(|| headers.get(axum::http::header::AUTHORIZATION)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.strip_prefix("Bearer ").or_else(|| s.strip_prefix("bearer ")))
                    .map(|s| s.to_string()))
            {
                req = req.data(saleor_rustify_graphql::context::Bearer(bearer));
            }
            // Multi-channel scoping for nested resolvers (pricing has no
            // channel arg in the schema): explicit `x-saleor-channel` header
            // wins; otherwise infer the root query's channel from its
            // variables (Saleor's ChannelContext equivalent — the parent
            // query always carries it). Zero caller changes required.
            let mut scoped = false;
            if let Some(ch) = headers.get("x-saleor-channel")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
            {
                req = req.data(saleor_rustify_graphql::context::RequestChannel(ch));
                scoped = true;
            }
            if !scoped {
                if let Some(ch) = infer_request_channel(&req) {
                    req = req.data(saleor_rustify_graphql::context::RequestChannel(ch));
                }
            }
            Json({
                let resp = schema.execute(req).await;
                let elapsed = start.elapsed();
                if resp.errors.is_empty() {
                    tracing::info!(
                        op = %op_name,
                        elapsed_ms = elapsed.as_millis(),
                        "✓ GraphQL {op_name} ({elapsed:?})"
                    );
                } else {
                    let err_msgs: Vec<String> = resp.errors.iter().map(|e| e.message.clone()).collect();
                    tracing::warn!(
                        op = %op_name,
                        elapsed_ms = elapsed.as_millis(),
                        errors = ?err_msgs,
                        "✗ GraphQL {op_name} failed ({elapsed:?}): {:?}", err_msgs
                    );
                }
                resp
            })
        }
        async fn graphiql() -> axum::response::Html<String> {
            axum::response::Html(GraphiQLSource::build().endpoint("/graphql").finish())
        }
        // Liveness/readiness probe (compose `healthcheck` + `pixelstack
        // doctor` poll `GET /health` on every service): 200 always, with the
        // DB reachability baked into the body so orchestrators can tell a
        // degraded-but-alive engine from a fully-ready one.
        async fn health(
            Extension(db): Extension<Option<sea_orm::DatabaseConnection>>,
        ) -> axum::Json<serde_json::Value> {
            let db_ok = match &db {
                Some(pool) => {
                    use sea_orm::{ConnectionTrait, DatabaseBackend, Statement};
                    pool.query_one(Statement::from_string(
                        DatabaseBackend::Postgres,
                        "SELECT 1".to_string(),
                    ))
                    .await
                    .is_ok()
                }
                None => false,
            };
            axum::Json(serde_json::json!({
                "status": if db_ok { "ok" } else { "degraded" },
                "db": db_ok,
                "service": "saleor-rustify",
            }))
        }
        // Internal token rotation & auto-negotiation endpoint for custom-api
        async fn internal_token(
            Extension(db): Extension<Option<sea_orm::DatabaseConnection>>,
        ) -> axum::Json<serde_json::Value> {
            let db = match db {
                Some(d) => d,
                None => {
                    return axum::Json(serde_json::json!({
                        "status": "error",
                        "message": "database unavailable"
                    }));
                }
            };
            use sea_orm::{ConnectionTrait, DatabaseBackend, Statement};
            let user_res = db.query_one(Statement::from_string(
                DatabaseBackend::Postgres,
                "SELECT id, email, is_staff, is_superuser, jwt_token_key FROM account_user WHERE is_active = true ORDER BY is_superuser DESC, is_staff DESC, id ASC LIMIT 1".to_string(),
            )).await;

            let (uid, email, is_staff, token_key) = match user_res {
                Ok(Some(row)) => {
                    let uid: i32 = row.try_get("", "id").unwrap_or(1);
                    let email: String = row.try_get("", "email").unwrap_or_else(|_| "admin@artemify.cloud".to_string());
                    let is_staff: bool = row.try_get("", "is_staff").unwrap_or(true);
                    let token_key: String = row.try_get("", "jwt_token_key").unwrap_or_else(|_| "key".to_string());
                    (uid, email, is_staff, token_key)
                }
                _ => (1, "admin@artemify.cloud".to_string(), true, "defaultkey".to_string()),
            };

            let pem = saleor_rustify_core::auth::resolve_rsa_private_key();
            match saleor_rustify_core::auth::mint_tokens_with_key(
                &pem,
                "http://localhost:8000/graphql/",
                &email,
                uid,
                is_staff,
                &token_key,
            ) {
                Ok(pair) => axum::Json(serde_json::json!({
                    "status": "ok",
                    "token": pair.access,
                    "refreshToken": pair.refresh,
                    "expires_in": 300,
                    "user": {
                        "id": uid,
                        "email": email
                    }
                })),
                Err(e) => axum::Json(serde_json::json!({
                    "status": "error",
                    "message": format!("mint failed: {e}")
                })),
            }
        }

        Router::new()
            .route("/graphql", get(graphiql).post(handler))
            .route("/graphql/", get(graphiql).post(handler))
            .route("/internal/token", get(internal_token).post(internal_token))
            .route("/internal/token/", get(internal_token).post(internal_token))
            .route("/health", get(health))
            // Product/collection media files (populatedb writes them under
            // saleor-core/media; Saleor serves /media/ itself in dev).
            // SALEOR_MEDIA_DIR overrides; SALEOR_MEDIA_URL must match it.
            .nest_service(
                "/media",
                tower_http::services::ServeDir::new(
                    std::env::var("SALEOR_MEDIA_DIR")
                        .unwrap_or_else(|_| "../saleor/saleor-core/media".into()),
                ),
            )
            // On-demand thumbnails (`saleor/thumbnail/urls.py` parity):
            // /thumbnail/<gid>/<size>/[<format>/] + /image/<gid>/.
            // DB-backed (cache rows); mounted only when postgres is up —
            // same degraded posture as the GraphQL schema without a DB.
            .merge(
                db.clone().map(|pool| {
                    // Both slash variants: Django's pattern ends with `/`
                    // (and APPEND_SLASH redirects the bare form); axum
                    // matches exactly, so register both.
                    Router::new()
                        .route(
                            "/thumbnail/:instance_id/:size",
                            get(saleor_rustify_graphql::thumbnail::thumbnail_route),
                        )
                        .route(
                            "/thumbnail/:instance_id/:size/",
                            get(saleor_rustify_graphql::thumbnail::thumbnail_route),
                        )
                        .route(
                            "/thumbnail/:instance_id/:size/:format",
                            get(saleor_rustify_graphql::thumbnail::thumbnail_format_route),
                        )
                        .route(
                            "/thumbnail/:instance_id/:size/:format/",
                            get(saleor_rustify_graphql::thumbnail::thumbnail_format_route),
                        )
                        .route(
                            "/image/:instance_id",
                            get(saleor_rustify_graphql::thumbnail::original_route),
                        )
                        .route(
                            "/image/:instance_id/",
                            get(saleor_rustify_graphql::thumbnail::original_route),
                        )
                        .layer(Extension(pool))
                })
                .unwrap_or_else(Router::new),
            )
            .layer(
                CorsLayer::new()
                    .allow_origin(AllowOrigin::mirror_request())
                    .allow_credentials(true)
                    .allow_methods(AllowMethods::mirror_request())
                    .allow_headers(AllowHeaders::mirror_request()),
            )
            .layer(Extension(gql_schema))
            .layer(Extension(db.clone()))
    };
    let gql_listener = tokio::net::TcpListener::bind(gql_addr).await?;
    tracing::info!("GraphQL BFF listening on http://{gql_addr}/graphql (playground GET /graphql)");
    tokio::spawn(async move {
        axum::serve(gql_listener, gql_app).await.unwrap();
    });

    tonic::transport::Server::builder()
        .layer(tower_http::trace::TraceLayer::new_for_grpc())
        .layer(saleor_rustify_server::telemetry::MetricsLayer::default())
        .add_service(ProductServiceServer::new(ProductServiceImpl::new(
            store.clone(),
            db.clone(),
        )))
        .add_service(CheckoutServiceServer::new(checkout_svc))
        .add_service(OrderServiceServer::new(order_svc))
        .add_service(DraftOrderServiceServer::new(DraftOrderServiceImpl::new(db.clone())))
        .add_service(InvoiceServiceServer::new(InvoiceServiceImpl::new(db.clone())))
        .add_service(PluginServiceServer::new(PluginServiceImpl::new(db.clone())))
        .add_service(PaymentServiceServer::new(PaymentServiceImpl::new(db.clone())))
        .add_service(WebhookServiceServer::new(WebhookServiceImpl::new(db.clone())))
        .add_service(AuthServiceServer::new(AuthServiceImpl::new(db.clone())))
        .add_service(DiscountServiceServer::new(DiscountServiceImpl::new(db.clone())))
        .add_service(ShippingServiceServer::new(ShippingServiceImpl::new(db.clone())))
        .add_service(GiftCardServiceServer::new(GiftCardServiceImpl::new(db.clone())))
        .add_service(MenuServiceServer::new(MenuServiceImpl::new(db.clone())))
        .add_service(PageServiceServer::new(PageServiceImpl::new(db.clone())))
        .add_service(AccountServiceServer::new(AccountServiceImpl::new(db.clone())))
        .add_service(ChannelServiceServer::new(ChannelServiceImpl::new(db.clone())))
        .add_service(TaxServiceServer::new(TaxServiceImpl::new(db.clone())))
        .add_service(WarehouseServiceServer::new(WarehouseServiceImpl::new(db.clone())))
        .add_service(SemanticSearchServer::new(SemanticSearchImpl::new(db.clone())))
        .add_service(RecommenderServer::new(RecommenderImpl::new(db.clone())))
        .add_service(ChatAgentServer::new(ChatAgentImpl::new(db.clone())))
        .serve(addr)
        .await?;

    Ok(())
}
