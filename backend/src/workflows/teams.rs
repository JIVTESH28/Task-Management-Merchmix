//! Team rules: who sees a team and who can leave it.

use uuid::Uuid;

use super::retry_aborted;
use crate::{
    error::{AppError, AppResult},
    helpers::validation,
    models::{
        teams::{AddMembersRequest, CreateTeamRequest, MembersResponse, Team, TeamsResponse},
        user::CurrentUser,
    },
    repositories::teams,
    state::AppState,
};

const MAX_NAME_CHARS: usize = 100;
const MAX_MEMBERS_PER_CALL: usize = 100;
const TEAM_FOREIGN_KEY: &str = "team_members_team_id_fkey";
pub const TEAM_NOT_FOUND: AppError = AppError::NotFound("Team not found.");

/// Returns every team for admins, and the caller's own teams for staff.
pub async fn list(state: &AppState, caller: &CurrentUser) -> AppResult<TeamsResponse> {
    let teams = teams::list(&state.db, caller.task_scope()).await?;
    Ok(TeamsResponse { teams })
}

/// Creates a team with the caller as its first member. A taken name is a conflict.
pub async fn create(
    state: &AppState,
    caller: &CurrentUser,
    request: CreateTeamRequest,
) -> AppResult<Team> {
    let name = validation::required_text("Team name", &request.name, MAX_NAME_CHARS)?;
    teams::create(&state.db, &name, caller.id)
        .await
        .map_err(|error| match error.as_database_error() {
            Some(source) if source.is_unique_violation() => {
                AppError::Conflict("A team with this name already exists.")
            }
            // Only the creator can be missing here, so this token belongs to a deleted user.
            Some(source) if source.is_foreign_key_violation() => AppError::Unauthorized,
            _ => error.into(),
        })
}

/// Returns the members. A team the caller cannot see looks missing.
pub async fn members(
    state: &AppState,
    caller: &CurrentUser,
    team_id: Uuid,
) -> AppResult<MembersResponse> {
    let mut connection = state.db.acquire().await?;
    if !teams::is_visible(&mut *connection, team_id, caller.task_scope()).await? {
        return Err(TEAM_NOT_FOUND);
    }
    let members = teams::members(&mut *connection, team_id).await?;
    Ok(MembersResponse { members })
}

/// Adds the users, all or nothing, and returns all members. Existing members are skipped.
pub async fn add_members(
    state: &AppState,
    team_id: Uuid,
    request: AddMembersRequest,
) -> AppResult<MembersResponse> {
    let user_ids = validation::unique_ids("users", request.user_ids, 1..=MAX_MEMBERS_PER_CALL)?;
    let mut connection = state.db.acquire().await?;
    teams::add_members(&mut *connection, team_id, &user_ids)
        .await
        .map_err(|error| match error.as_database_error() {
            Some(source) if source.constraint() == Some(TEAM_FOREIGN_KEY) => TEAM_NOT_FOUND,
            Some(source) if source.is_foreign_key_violation() => {
                AppError::NotFound("One or more users were not found.")
            }
            _ => error.into(),
        })?;
    let members = teams::members(&mut *connection, team_id).await?;
    Ok(MembersResponse { members })
}

/// Removes a member who has no open tasks in the team.
pub async fn remove_member(state: &AppState, team_id: Uuid, user_id: Uuid) -> AppResult<()> {
    retry_aborted(|| remove_in_transaction(state, team_id, user_id)).await
}

/// Locks the membership, checks for open tasks and deletes the membership.
async fn remove_in_transaction(state: &AppState, team_id: Uuid, user_id: Uuid) -> AppResult<()> {
    let mut transaction = state.db.begin().await?;
    if !teams::lock_member(&mut *transaction, team_id, user_id).await? {
        return Err(AppError::NotFound("This user is not in the team."));
    }
    // This runs after the lock, so it sees assignments that committed while waiting for it.
    if teams::has_open_tasks(&mut *transaction, team_id, user_id).await? {
        return Err(AppError::Conflict(
            "This member still has open tasks in the team.",
        ));
    }
    teams::remove_member(&mut *transaction, team_id, user_id).await?;
    Ok(transaction.commit().await?)
}
