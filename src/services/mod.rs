pub mod albums;
pub mod artists;
pub mod auth;
pub mod indexers;

pub use albums::AlbumService;
pub use artists::ArtistService;
pub use auth::{AuthService, AuthStatus, AuthUser};
pub use indexers::IndexerService;

use serde::Serialize;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::repositories::RepositoryError;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationError {
    pub property_name: String,
    pub error_message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempted_value: Option<serde_json::Value>,
    pub severity: &'static str,
}

impl ValidationError {
    pub fn new(property_name: impl Into<String>, error_message: impl Into<String>) -> Self {
        Self {
            property_name: property_name.into(),
            error_message: error_message.into(),
            attempted_value: None,
            severity: "error",
        }
    }

    pub fn with_attempted(mut self, attempted_value: impl Into<serde_json::Value>) -> Self {
        self.attempted_value = Some(attempted_value.into());
        self
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("validation failed")]
    Validation(Vec<ValidationError>),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("not implemented: {0}")]
    NotImplemented(String),
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl From<RepositoryError> for ServiceError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound("record not found".to_string()),
            RepositoryError::Conflict => Self::Conflict("record already exists".to_string()),
            RepositoryError::Internal(error) => Self::Internal(error),
        }
    }
}

pub fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_default()
}

pub(crate) fn validate_date(
    property: &str,
    label: &str,
    value: &str,
) -> Result<String, ValidationError> {
    let value = value.trim();
    let parsed = (|| {
        let mut parts = value.split('-');
        let year: i32 = parts.next()?.parse().ok()?;
        let month: u8 = parts.next()?.parse().ok()?;
        let day: u8 = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        let month = time::Month::try_from(month).ok()?;
        time::Date::from_calendar_date(year, month, day).ok()
    })();

    if parsed.is_none() {
        return Err(ValidationError::new(
            property,
            format!("{label} must be a valid date in YYYY-MM-DD format"),
        )
        .with_attempted(value));
    }

    Ok(value.to_string())
}

pub(crate) fn validate_choice(
    property: &str,
    label: &str,
    choices: &[&str],
    value: &str,
) -> Result<String, ValidationError> {
    let value = value.trim();
    let Some(canonical) = choices
        .iter()
        .find(|candidate| candidate.eq_ignore_ascii_case(value))
    else {
        return Err(ValidationError::new(
            property,
            format!("{label} must be one of {}", choices.join(", ")),
        )
        .with_attempted(value));
    };

    Ok((*canonical).to_string())
}

pub(crate) fn validate_string_list(
    property: &str,
    label: &str,
    values: &[String],
) -> Result<Vec<String>, ValidationError> {
    let mut cleaned = Vec::with_capacity(values.len());
    for value in values {
        let value = value.trim();
        if value.is_empty() {
            return Err(ValidationError::new(
                property,
                format!("{label} entries must not be empty"),
            ));
        }
        cleaned.push(value.to_string());
    }
    cleaned.sort();
    cleaned.dedup();
    Ok(cleaned)
}

pub(crate) fn validate_uuid(
    property: &str,
    label: &str,
    value: &str,
) -> Result<String, ValidationError> {
    let value = value.trim();
    if uuid::Uuid::parse_str(value).is_err() {
        return Err(ValidationError::new(
            property,
            format!("{label} must be a valid MusicBrainz id"),
        )
        .with_attempted(value));
    }
    Ok(value.to_string())
}
