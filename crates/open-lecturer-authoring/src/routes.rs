#![allow(clippy::disallowed_types)]

use axum::Router;
use axum::extract::{Extension, Json, State};
use axum::routing::{get, post};
use open_lecturer_api_types::{ApiResponse, AuthoringEnginesResponse, LatexCompileRequest, LatexCompileResponse};
use open_lecturer_auth::CurrentUser;
use open_lecturer_common::ApiError;

use crate::service;
use crate::state::AuthoringRouterState;

pub fn authoring_routes(state: AuthoringRouterState) -> Router {
    Router::new()
        .route("/api/authoring/engines", get(list_engines))
        .route("/api/authoring/latex/compile", post(compile_latex))
        .with_state(state)
}

async fn list_engines(
    State(_state): State<AuthoringRouterState>,
    Extension(_user): Extension<CurrentUser>,
) -> Result<Json<ApiResponse<AuthoringEnginesResponse>>, ApiError> {
    Ok(Json(ApiResponse::ok(service::detect_engines().await)))
}

async fn compile_latex(
    State(state): State<AuthoringRouterState>,
    Extension(user): Extension<CurrentUser>,
    Json(request): Json<LatexCompileRequest>,
) -> Result<Json<ApiResponse<LatexCompileResponse>>, ApiError> {
    let work_dir = state.work_dir.join(&user.id);
    let response = service::compile_latex(&work_dir, request).await?;
    Ok(Json(ApiResponse::ok(response)))
}
