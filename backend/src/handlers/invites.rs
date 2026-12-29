//! Invite handlers. Tokens travel in request bodies, so they stay out of URLs and request logs.

use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use crate::{
    error::{AppResult, ErrorBody},
    extractors::{AdminUser, ApiJson, ApiPath},
    models::{
        invites::{
            AcceptInviteRequest, CreateInviteRequest, CreatedInvite, InvitePreview,
            InvitesResponse, PreviewInviteRequest,
        },
        user::User,
    },
    state::AppState,
    workflows::invites,
};

/// Creates an invite and shows its token once. Admin only.
#[utoipa::path(post, path = "/invites", tag = "invites", security(("bearer" = [])),
    request_body = CreateInviteRequest, responses(
    (status = 201, body = CreatedInvite),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody),
    (status = 409, body = ErrorBody)
))]
pub async fn create(
    State(state): State<AppState>,
    AdminUser(caller): AdminUser,
    ApiJson(request): ApiJson<CreateInviteRequest>,
) -> AppResult<(StatusCode, Json<CreatedInvite>)> {
    let invite = invites::create(&state, &caller, request).await?;
    Ok((StatusCode::CREATED, Json(invite)))
}

/// Lists pending invites, newest first. Admin only.
#[utoipa::path(get, path = "/invites", tag = "invites", security(("bearer" = [])), responses(
    (status = 200, body = InvitesResponse),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody)
))]
pub async fn list(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> AppResult<Json<InvitesResponse>> {
    invites::list(&state).await.map(Json)
}

/// Withdraws an invite that has not been accepted. Admin only.
#[utoipa::path(delete, path = "/invites/{id}", tag = "invites", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Invite ID")), responses(
    (status = 204, description = "Deleted"),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn delete(
    State(state): State<AppState>,
    _admin: AdminUser,
    ApiPath(id): ApiPath<Uuid>,
) -> AppResult<StatusCode> {
    invites::delete(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Shows who an invite token is for.
#[utoipa::path(post, path = "/invites/preview", tag = "invites",
    request_body = PreviewInviteRequest, responses(
    (status = 200, body = InvitePreview),
    (status = 400, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn preview(
    State(state): State<AppState>,
    ApiJson(request): ApiJson<PreviewInviteRequest>,
) -> AppResult<Json<InvitePreview>> {
    invites::preview(&state, request).await.map(Json)
}

/// Creates the invited account with a password. Each token works once.
#[utoipa::path(post, path = "/invites/accept", tag = "invites",
    request_body = AcceptInviteRequest, responses(
    (status = 201, body = User),
    (status = 400, body = ErrorBody),
    (status = 404, body = ErrorBody),
    (status = 409, body = ErrorBody)
))]
pub async fn accept(
    State(state): State<AppState>,
    ApiJson(request): ApiJson<AcceptInviteRequest>,
) -> AppResult<(StatusCode, Json<User>)> {
    let user = invites::accept(&state, request).await?;
    Ok((StatusCode::CREATED, Json(user)))
}
