//! Checks shared by the reports that cover a period.

use chrono::NaiveDate;
use sqlx::PgConnection;
use uuid::Uuid;

use super::teams::TEAM_NOT_FOUND;
use crate::{
    error::{AppError, AppResult},
    helpers::validation,
    repositories::{boards, teams},
};

const MAX_DAYS: i64 = 366;

/// Accepts periods that do not end before they start and are not too long.
pub fn check_days(from: NaiveDate, to: NaiveDate) -> AppResult<()> {
    validation::date(Some(from))?;
    validation::date(Some(to))?;
    match (to - from).num_days() + 1 {
        1..=MAX_DAYS => Ok(()),
        _ => Err(AppError::Validation(format!(
            "The period must cover 1 to {MAX_DAYS} days."
        ))),
    }
}

/// Fails with 404 when the team or board is unknown, hidden, or the board is in another team.
pub async fn check_places(
    connection: &mut PgConnection,
    member_id: Option<Uuid>,
    team_id: Option<Uuid>,
    board_id: Option<Uuid>,
) -> AppResult<()> {
    if let Some(team_id) = team_id
        && !teams::is_visible(&mut *connection, team_id, member_id).await?
    {
        return Err(TEAM_NOT_FOUND);
    }
    if let Some(board_id) = board_id {
        boards::find(&mut *connection, board_id, member_id)
            .await?
            .filter(|board| team_id.is_none_or(|team_id| board.team_id == team_id))
            .ok_or(AppError::NotFound("Board not found."))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periods_are_limited() {
        let day = |text: &str| text.parse::<NaiveDate>().unwrap();
        assert!(check_days(day("2026-01-01"), day("2026-01-01")).is_ok());
        assert!(check_days(day("2026-01-01"), day("2027-01-01")).is_ok());
        assert!(check_days(day("2026-01-01"), day("2027-01-02")).is_err());
        assert!(check_days(day("2026-01-02"), day("2026-01-01")).is_err());
    }
}
