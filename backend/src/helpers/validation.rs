//! Input checks shared by the services. Each returns the cleaned value or a 400 error.

use std::{collections::BTreeSet, ops::RangeInclusive};

use uuid::Uuid;

use chrono::{Datelike, NaiveDate};

use crate::error::{AppError, AppResult};

pub const MAX_EMAIL_CHARS: usize = 254;
pub const MIN_NEW_PASSWORD_CHARS: usize = 10;
pub const MAX_PASSWORD_CHARS: usize = 128;
pub const MAX_BOARD_NAME_CHARS: usize = 100;
pub const MAX_STATUS_NAME_CHARS: usize = 40;
pub const MAX_TITLE_CHARS: usize = 200;
pub const MAX_DESCRIPTION_CHARS: usize = 5_000;
pub const MAX_TASKS_PER_ASSIGNMENT: usize = 100;
pub const OTP_DIGITS: usize = 6;

/// Builds a validation error from a message.
fn invalid(message: impl Into<String>) -> AppError {
    AppError::Validation(message.into())
}

/// Rejects text over the limit or containing NUL, which Postgres text columns cannot hold.
fn check_text(field: &str, value: &str, max_chars: usize) -> AppResult<()> {
    if value.contains('\0') {
        return Err(invalid(format!("{field} contains an invalid character.")));
    }
    if value.chars().count() > max_chars {
        return Err(invalid(format!(
            "{field} must be at most {max_chars} characters."
        )));
    }
    Ok(())
}

/// Returns the email trimmed and lowercased.
pub fn email(value: &str) -> AppResult<String> {
    let email = value.trim().to_lowercase();
    check_text("Email", &email, MAX_EMAIL_CHARS)?;
    let well_formed = email.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty() && !domain.is_empty() && !domain.contains('@')
    });
    if !well_formed || email.chars().any(is_unseen) {
        return Err(invalid("Enter a valid email address."));
    }
    Ok(email)
}

/// Reports whether a character is a space, a control code or an invisible formatting mark.
///
/// Formatting marks can hide or reorder text wherever the email is shown.
fn is_unseen(character: char) -> bool {
    character.is_whitespace()
        || character.is_control()
        || matches!(character,
            '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
            | '\u{e0000}'..='\u{e007f}')
}

/// Accepts a non-empty password up to the length limit.
pub fn password(value: &str) -> AppResult<()> {
    match value.chars().count() {
        0 => Err(invalid("Password is required.")),
        1..=MAX_PASSWORD_CHARS => Ok(()),
        _ => Err(invalid(format!(
            "Password must be at most {MAX_PASSWORD_CHARS} characters."
        ))),
    }
}

/// Returns the code trimmed, if it is exactly six digits.
pub fn otp_code(value: &str) -> AppResult<&str> {
    let code = value.trim();
    if code.len() == OTP_DIGITS && code.bytes().all(|byte| byte.is_ascii_digit()) {
        Ok(code)
    } else {
        Err(invalid(format!("Code must be {OTP_DIGITS} digits.")))
    }
}

/// Returns the title trimmed, if it is non-empty and short enough.
pub fn title(value: &str) -> AppResult<String> {
    let title = value.trim();
    if title.is_empty() {
        return Err(invalid("Title is required."));
    }
    check_text("Title", title, MAX_TITLE_CHARS)?;
    Ok(title.to_owned())
}

/// Returns the board name trimmed, if it is non-empty and short enough.
pub fn board_name(value: &str) -> AppResult<String> {
    let name = value.trim();
    if name.is_empty() {
        return Err(invalid("Name is required."));
    }
    check_text("Name", name, MAX_BOARD_NAME_CHARS)?;
    Ok(name.to_owned())
}

/// Accepts dates with a four-digit year, which is the only form clients receive back.
pub fn date(value: Option<NaiveDate>) -> AppResult<()> {
    match value {
        Some(date) if !(1..=9999).contains(&date.year()) => {
            Err(invalid("Dates must be between years 0001 and 9999."))
        }
        _ => Ok(()),
    }
}

/// Returns the description trimmed, if it is short enough.
pub fn description(value: &str) -> AppResult<String> {
    let description = value.trim();
    check_text("Description", description, MAX_DESCRIPTION_CHARS)?;
    Ok(description.to_owned())
}

/// Returns the text trimmed, if it is short enough. It may be empty.
pub fn optional_text(field: &str, value: &str, max_chars: usize) -> AppResult<String> {
    let text = value.trim();
    check_text(field, text, max_chars)?;
    Ok(text.to_owned())
}

/// Returns the text trimmed, if it is non-empty and short enough.
pub fn required_text(field: &str, value: &str, max_chars: usize) -> AppResult<String> {
    let text = value.trim();
    if text.is_empty() {
        return Err(invalid(format!("{field} is required.")));
    }
    check_text(field, text, max_chars)?;
    Ok(text.to_owned())
}

/// Accepts a password for a new account if its length is within the limits.
pub fn new_password(value: &str) -> AppResult<()> {
    if (MIN_NEW_PASSWORD_CHARS..=MAX_PASSWORD_CHARS).contains(&value.chars().count()) {
        return Ok(());
    }
    Err(invalid(format!(
        "Password must be {MIN_NEW_PASSWORD_CHARS} to {MAX_PASSWORD_CHARS} characters."
    )))
}

/// Returns the IDs sorted and without repeats, if their number is allowed.
pub fn unique_ids(
    noun: &str,
    ids: Vec<Uuid>,
    allowed: RangeInclusive<usize>,
) -> AppResult<Vec<Uuid>> {
    let unique: Vec<Uuid> = ids
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if allowed.contains(&unique.len()) {
        return Ok(unique);
    }
    Err(invalid(format!(
        "Select between {} and {} {noun}.",
        allowed.start(),
        allowed.end()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_is_normalised() {
        assert_eq!(email("  Admin@Example.COM ").unwrap(), "admin@example.com");
    }

    #[test]
    fn bad_emails_are_rejected() {
        let long = format!("{}@example.com", "a".repeat(MAX_EMAIL_CHARS));
        for value in [
            "",
            "admin",
            "@example.com",
            "a@",
            "a@b@c",
            "a b@c",
            "a\0@b",
            "a\x1b[31m@b.c",
            "a@b\u{9b}.c",
            "a\u{202e}b@c.d",
            "a@b\u{200b}.c",
            &long,
        ] {
            assert!(email(value).is_err(), "{value:?}");
        }
    }

    #[test]
    fn code_must_be_six_digits() {
        assert_eq!(otp_code(" 012345 ").unwrap(), "012345");
        for value in ["", "12345", "1234567", "12345a", "１２３４５６"] {
            assert!(otp_code(value).is_err(), "{value:?}");
        }
    }

    #[test]
    fn title_limits_count_characters() {
        assert!(title(&"é".repeat(MAX_TITLE_CHARS)).is_ok());
        assert!(title(&"é".repeat(MAX_TITLE_CHARS + 1)).is_err());
        assert!(title("   ").is_err());
        assert!(title("a\0b").is_err());
    }

    #[test]
    fn password_limits() {
        assert!(password("").is_err());
        assert!(password(&"a".repeat(MAX_PASSWORD_CHARS)).is_ok());
        assert!(password(&"a".repeat(MAX_PASSWORD_CHARS + 1)).is_err());
    }

    #[test]
    fn new_password_limits_count_characters() {
        for (length, accepted) in [(9, false), (10, true), (128, true), (129, false)] {
            assert_eq!(
                new_password(&"é".repeat(length)).is_ok(),
                accepted,
                "{length}"
            );
        }
    }
}
