use axum::Router;
use axum::extract::{Extension, Query, State};
use axum::routing::get;
use axum::{Json, extract::Path};
use serde::Deserialize;

use open_lecturer_api_types::{
    ApiResponse, ZoteroCollectionResponse, ZoteroReferencePageResponse, ZoteroStatusResponse,
};
use open_lecturer_auth::CurrentUser;
use open_lecturer_common::ApiError;

use crate::error::ZoteroError;
use crate::state::ZoteroRouterState;

impl From<ZoteroError> for ApiError {
    fn from(error: ZoteroError) -> Self {
        match error {
            ZoteroError::Unavailable => Self::BadGateway(
                "Zotero is unavailable. Open Zotero and enable its local API in Settings → Advanced.".into(),
            ),
            ZoteroError::BadRequest(message) => Self::BadRequest(message),
            ZoteroError::NotFound => Self::NotFound("Zotero item not found".into()),
            ZoteroError::InvalidResponse => Self::BadGateway("Zotero returned an unsupported response".into()),
            ZoteroError::RequestFailed => Self::BadGateway("Zotero request failed".into()),
        }
    }
}

pub fn zotero_routes(state: ZoteroRouterState) -> Router {
    Router::new()
        .route("/api/zotero/status", get(status))
        .route("/api/zotero/collections", get(collections))
        .route("/api/zotero/references", get(references))
        .route("/api/zotero/references/{key}/bibtex", get(bibtex))
        .with_state(state)
}

async fn status(
    State(state): State<ZoteroRouterState>,
    Extension(_user): Extension<CurrentUser>,
) -> Json<ApiResponse<ZoteroStatusResponse>> {
    Json(ApiResponse::ok(state.service.status().await))
}

async fn collections(
    State(state): State<ZoteroRouterState>,
    Extension(_user): Extension<CurrentUser>,
) -> Result<Json<ApiResponse<Vec<ZoteroCollectionResponse>>>, ApiError> {
    Ok(Json(ApiResponse::ok(state.service.collections().await?)))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReferenceQuery {
    collection_key: Option<String>,
    q: Option<String>,
    start: Option<u32>,
    limit: Option<u32>,
}

async fn references(
    State(state): State<ZoteroRouterState>,
    Extension(_user): Extension<CurrentUser>,
    Query(query): Query<ReferenceQuery>,
) -> Result<Json<ApiResponse<ZoteroReferencePageResponse>>, ApiError> {
    let start = query.start.unwrap_or(0).min(10_000);
    let limit = query.limit.unwrap_or(50).clamp(1, 100);
    let page = state
        .service
        .references(query.collection_key.as_deref(), query.q.as_deref(), start, limit)
        .await?;
    Ok(Json(ApiResponse::ok(page)))
}

async fn bibtex(
    State(state): State<ZoteroRouterState>,
    Extension(_user): Extension<CurrentUser>,
    Path(key): Path<String>,
) -> Result<Json<ApiResponse<String>>, ApiError> {
    let text = state.service.bibtex(&key).await?;
    Ok(Json(ApiResponse::ok(text)))
}
