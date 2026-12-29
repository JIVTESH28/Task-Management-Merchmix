//! Team handlers.

use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use crate::{
    error::{AppResult, ErrorBody},
    extractors::{AdminUser, ApiJson, ApiPath},
    models::{
        teams::{AddMembersRequest, CreateTeamRequest, MembersResponse, Team, TeamsResponse},
        user::CurrentUser,
    },
    state::AppState,
    workflows::teams,
};

/// Lists teams. Staff see only their own.
#[utoipa::path(get, path = "/teams", tag = "teams", security(("bearer" = [])), responses(
    (status = 200, body = TeamsResponse),
    (status = 401, body = ErrorBody)
))]
pub async fn list(
    State(state): State<AppState>,
    caller: CurrentUser,
) -> AppResult<Json<TeamsResponse>> {
    teams::list(&state, &caller).await.map(Json)
}

/// Creates a team with the caller as a member. Admin only.
#[utoipa::path(post, path = "/teams", tag = "teams", security(("bearer" = [])),
    request_body = CreateTeamRequest, responses(
    (status = 201, body = Team),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 409, body = ErrorBody)
))]
pub async fn create(
    State(state): State<AppState>,
    AdminUser(caller): AdminUser,
    ApiJson(request): ApiJson<CreateTeamRequest>,
) -> AppResult<(StatusCode, Json<Team>)> {
    let team = teams::create(&state, &caller, request).await?;
    Ok((StatusCode::CREATED, Json(team)))
}

/// Lists a team's members. Staff must belong to the team.
#[utoipa::path(get, path = "/teams/{id}/members", tag = "teams", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Team ID")), responses(
    (status = 200, body = MembersResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn members(
    State(state): State<AppState>,
    caller: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> AppResult<Json<MembersResponse>> {
    teams::members(&state, &caller, id).await.map(Json)
}

/// Adds users to a team, all or nothing. Safe to repeat. Admin only.
#[utoipa::path(post, path = "/teams/{id}/members", tag = "teams", security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Team ID")),
    request_body = AddMembersRequest, responses(
    (status = 200, body = MembersResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody)
))]
pub async fn add_members(
    State(state): State<AppState>,
    _admin: AdminUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(request): ApiJson<AddMembersRequest>,
) -> AppResult<Json<MembersResponse>> {
    teams::add_members(&state, id, request).await.map(Json)
}

/// Removes a member who has no open tasks in the team. Admin only.
#[utoipa::path(delete, path = "/teams/{id}/members/{user_id}", tag = "teams",
    security(("bearer" = [])), params(
    ("id" = Uuid, Path, description = "Team ID"),
    ("user_id" = Uuid, Path, description = "User ID")
), responses(
    (status = 204, description = "Removed"),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody),
    (status = 404, body = ErrorBody),
    (status = 409, body = ErrorBody)
))]
pub async fn remove_member(
    State(state): State<AppState>,
    _admin: AdminUser,
    ApiPath((id, user_id)): ApiPath<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    teams::remove_member(&state, id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
