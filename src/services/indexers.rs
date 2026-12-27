use std::collections::HashSet;
use std::sync::Arc;

use serde_json::Value;

use super::{ServiceError, ValidationError, now_rfc3339};
use crate::models::{Indexer, IndexerField};
use crate::repositories::{IndexerChanges, IndexerRepository, NewIndexer, RepositoryError};

pub const MASKED_SECRET: &str = "********";
const MAX_FIELDS: usize = 200;
const MAX_NAME: usize = 200;
const MAX_IMPLEMENTATION: usize = 100;
const MAX_CONFIG_CONTRACT: usize = 100;
const MAX_FIELD_NAME: usize = 100;

pub fn is_secret_field_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    ["apikey", "password", "token", "secret"]
        .iter()
        .any(|needle| lower.contains(needle))
}

#[derive(Debug, Default)]
pub struct IndexerInputData {
    pub id: Option<i64>,
    pub name: Option<String>,
    pub implementation: Option<String>,
    pub config_contract: Option<String>,
    pub enable_rss: Option<bool>,
    pub enable_automatic_search: Option<bool>,
    pub enable_interactive_search: Option<bool>,
    pub priority: Option<i64>,
    pub download_client_id: Option<i64>,
    pub tags: Option<Vec<i64>>,
    pub fields: Option<Vec<Value>>,
}

pub struct IndexerService {
    repository: Arc<dyn IndexerRepository>,
}

impl IndexerService {
    pub fn new(repository: Arc<dyn IndexerRepository>) -> Self {
        Self { repository }
    }

    pub async fn list(&self) -> Result<Vec<Indexer>, ServiceError> {
        Ok(self.repository.list().await?)
    }

    pub async fn get(&self, id: i64) -> Result<Indexer, ServiceError> {
        self.repository
            .get(id)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("indexer {id}")))
    }

    pub async fn create(&self, input: IndexerInputData) -> Result<Indexer, ServiceError> {
        let built = self.validate_new(input).await?;
        let name = built.name.clone();
        let indexer = NewIndexer {
            name: built.name,
            implementation: built.implementation,
            config_contract: built.config_contract,
            enable_rss: built.enable_rss,
            enable_automatic_search: built.enable_automatic_search,
            enable_interactive_search: built.enable_interactive_search,
            priority: built.priority,
            download_client_id: built.download_client_id,
            tags: built.tags,
            fields: built.fields,
            added: built.added,
            created_at: built.created_at,
            updated_at: built.updated_at,
        };

        match self.repository.create(indexer).await {
            Ok(indexer) => Ok(indexer),
            Err(RepositoryError::Conflict) => Err(name_conflict(&name)),
            Err(error) => Err(error.into()),
        }
    }

    pub async fn update(&self, id: i64, input: IndexerInputData) -> Result<Indexer, ServiceError> {
        let existing = self.get(id).await?;
        let updated = self.build_updated(&existing, input).await?;
        let name = updated.name.clone();
        let changes = IndexerChanges {
            name: Some(updated.name),
            implementation: Some(updated.implementation),
            config_contract: Some(updated.config_contract),
            enable_rss: Some(updated.enable_rss),
            enable_automatic_search: Some(updated.enable_automatic_search),
            enable_interactive_search: Some(updated.enable_interactive_search),
            priority: Some(updated.priority),
            download_client_id: Some(updated.download_client_id),
            tags: Some(updated.tags),
            fields: Some(updated.fields),
            updated_at: updated.updated_at,
        };

        match self.repository.update(id, changes).await {
            Ok(Some(indexer)) => Ok(indexer),
            Ok(None) => Err(ServiceError::NotFound(format!("indexer {id}"))),
            Err(RepositoryError::Conflict) => Err(name_conflict(&name)),
            Err(error) => Err(error.into()),
        }
    }

    pub async fn delete(&self, id: i64) -> Result<(), ServiceError> {
        if !self.repository.delete(id).await? {
            return Err(ServiceError::NotFound(format!("indexer {id}")));
        }

        Ok(())
    }

    pub async fn test(&self, input: IndexerInputData) -> Result<Indexer, ServiceError> {
        let requested_id = input.id;
        if let Some(id) = requested_id.filter(|id| *id > 0)
            && let Some(existing) = self.repository.get(id).await?
        {
            return self.build_updated(&existing, input).await;
        }

        let mut indexer = self.validate_new(input).await?;
        indexer.id = requested_id.unwrap_or(0);
        Ok(indexer)
    }

    async fn validate_new(&self, input: IndexerInputData) -> Result<Indexer, ServiceError> {
        let mut errors = Vec::new();

        let name = match validate_name(input.name.as_deref().unwrap_or("")) {
            Ok(name) => {
                if self.repository.get_by_name(&name).await?.is_some() {
                    errors.push(
                        ValidationError::new("name", "An indexer with this name already exists")
                            .with_attempted(name.as_str()),
                    );
                }
                Some(name)
            }
            Err(error) => {
                errors.push(error);
                None
            }
        };

        let implementation =
            match validate_implementation(input.implementation.as_deref().unwrap_or("")) {
                Ok(implementation) => Some(implementation),
                Err(error) => {
                    errors.push(error);
                    None
                }
            };

        let config_contract = match input.config_contract.as_deref() {
            Some(raw) => match validate_config_contract(raw) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => Some(
                implementation
                    .as_deref()
                    .map(|implementation| format!("{implementation}Settings"))
                    .unwrap_or_default(),
            ),
        };

        let priority = match validate_priority(input.priority.unwrap_or(25)) {
            Ok(value) => Some(value),
            Err(error) => {
                errors.push(error);
                None
            }
        };

        let tags = match validate_tags(input.tags.as_deref().unwrap_or(&[])) {
            Ok(tags) => Some(tags),
            Err(mut tag_errors) => {
                errors.append(&mut tag_errors);
                None
            }
        };

        let fields = match validate_fields(input.fields.as_deref().unwrap_or(&[]), None) {
            Ok(fields) => Some(fields),
            Err(mut field_errors) => {
                errors.append(&mut field_errors);
                None
            }
        };

        if !errors.is_empty() {
            return Err(ServiceError::Validation(errors));
        }

        let now = now_rfc3339();
        Ok(Indexer {
            id: 0,
            name: name.unwrap_or_default(),
            implementation: implementation.unwrap_or_default(),
            config_contract: config_contract.unwrap_or_default(),
            enable_rss: input.enable_rss.unwrap_or(true),
            enable_automatic_search: input.enable_automatic_search.unwrap_or(true),
            enable_interactive_search: input.enable_interactive_search.unwrap_or(true),
            priority: priority.unwrap_or(25),
            download_client_id: input.download_client_id.unwrap_or(0),
            tags: tags.unwrap_or_default(),
            fields: fields.unwrap_or_default(),
            added: now.clone(),
            created_at: now.clone(),
            updated_at: now,
        })
    }

    async fn build_updated(
        &self,
        existing: &Indexer,
        input: IndexerInputData,
    ) -> Result<Indexer, ServiceError> {
        let mut errors = Vec::new();

        let name = match input.name {
            Some(raw) => match validate_name(&raw) {
                Ok(name) => {
                    if let Some(found) = self.repository.get_by_name(&name).await?
                        && found.id != existing.id
                    {
                        errors.push(
                            ValidationError::new(
                                "name",
                                "An indexer with this name already exists",
                            )
                            .with_attempted(name.as_str()),
                        );
                    }
                    Some(name)
                }
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };

        let implementation = match input.implementation {
            Some(raw) => match validate_implementation(&raw) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };

        let config_contract = match input.config_contract {
            Some(raw) => match validate_config_contract(&raw) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };

        let priority = match input.priority {
            Some(value) => match validate_priority(value) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };

        let tags = match input.tags {
            Some(tags) => match validate_tags(&tags) {
                Ok(tags) => Some(tags),
                Err(mut tag_errors) => {
                    errors.append(&mut tag_errors);
                    None
                }
            },
            None => None,
        };

        let fields = match input.fields {
            Some(raw_fields) => match validate_fields(&raw_fields, Some(&existing.fields)) {
                Ok(fields) => Some(fields),
                Err(mut field_errors) => {
                    errors.append(&mut field_errors);
                    None
                }
            },
            None => None,
        };

        if !errors.is_empty() {
            return Err(ServiceError::Validation(errors));
        }

        Ok(Indexer {
            id: existing.id,
            name: name.unwrap_or_else(|| existing.name.clone()),
            implementation: implementation.unwrap_or_else(|| existing.implementation.clone()),
            config_contract: config_contract.unwrap_or_else(|| existing.config_contract.clone()),
            enable_rss: input.enable_rss.unwrap_or(existing.enable_rss),
            enable_automatic_search: input
                .enable_automatic_search
                .unwrap_or(existing.enable_automatic_search),
            enable_interactive_search: input
                .enable_interactive_search
                .unwrap_or(existing.enable_interactive_search),
            priority: priority.unwrap_or(existing.priority),
            download_client_id: input
                .download_client_id
                .unwrap_or(existing.download_client_id),
            tags: tags.unwrap_or_else(|| existing.tags.clone()),
            fields: fields.unwrap_or_else(|| existing.fields.clone()),
            added: existing.added.clone(),
            created_at: existing.created_at.clone(),
            updated_at: now_rfc3339(),
        })
    }
}

fn name_conflict(name: &str) -> ServiceError {
    ServiceError::Validation(vec![
        ValidationError::new("name", "An indexer with this name already exists")
            .with_attempted(name),
    ])
}

fn validate_name(value: &str) -> Result<String, ValidationError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(ValidationError::new("name", "Name is required"));
    }
    if value.chars().count() > MAX_NAME {
        return Err(ValidationError::new(
            "name",
            format!("Name must not exceed {MAX_NAME} characters"),
        ));
    }
    Ok(value.to_string())
}

fn validate_implementation(value: &str) -> Result<String, ValidationError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(ValidationError::new(
            "implementation",
            "Implementation is required",
        ));
    }
    if value.chars().count() > MAX_IMPLEMENTATION {
        return Err(ValidationError::new(
            "implementation",
            format!("Implementation must not exceed {MAX_IMPLEMENTATION} characters"),
        ));
    }
    if value.eq_ignore_ascii_case("newznab") {
        return Ok("Newznab".to_string());
    }
    if value.eq_ignore_ascii_case("torznab") {
        return Ok("Torznab".to_string());
    }
    Ok(value.to_string())
}

fn validate_config_contract(value: &str) -> Result<String, ValidationError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(ValidationError::new(
            "configContract",
            "ConfigContract must not be empty",
        ));
    }
    if value.chars().count() > MAX_CONFIG_CONTRACT {
        return Err(ValidationError::new(
            "configContract",
            format!("ConfigContract must not exceed {MAX_CONFIG_CONTRACT} characters"),
        ));
    }
    Ok(value.to_string())
}

fn validate_priority(value: i64) -> Result<i64, ValidationError> {
    if !(1..=50).contains(&value) {
        return Err(
            ValidationError::new("priority", "Priority must be between 1 and 50")
                .with_attempted(value),
        );
    }
    Ok(value)
}

fn validate_tags(tags: &[i64]) -> Result<Vec<i64>, Vec<ValidationError>> {
    let mut errors = Vec::new();
    for tag in tags {
        if *tag < 0 {
            errors.push(
                ValidationError::new("tags", "Tags must be non-negative integers")
                    .with_attempted(*tag),
            );
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    let mut cleaned = tags.to_vec();
    cleaned.sort_unstable();
    cleaned.dedup();
    Ok(cleaned)
}

fn validate_fields(
    raw_fields: &[Value],
    existing: Option<&[IndexerField]>,
) -> Result<Vec<IndexerField>, Vec<ValidationError>> {
    let mut errors = Vec::new();
    if raw_fields.len() > MAX_FIELDS {
        errors.push(ValidationError::new(
            "fields",
            format!("Fields must not exceed {MAX_FIELDS} entries"),
        ));
    }

    let mut fields = Vec::new();
    let mut seen = HashSet::new();
    for (index, raw) in raw_fields.iter().take(MAX_FIELDS).enumerate() {
        let Some(object) = raw.as_object() else {
            errors.push(ValidationError::new(
                format!("fields[{index}]"),
                "Field must be an object",
            ));
            continue;
        };

        let name = match object.get("name").and_then(Value::as_str) {
            Some(name) => name.trim(),
            None => {
                errors.push(ValidationError::new(
                    format!("fields[{index}].name"),
                    "Field name is required",
                ));
                continue;
            }
        };
        if name.is_empty() {
            errors.push(ValidationError::new(
                format!("fields[{index}].name"),
                "Field name is required",
            ));
            continue;
        }
        if name.chars().count() > MAX_FIELD_NAME {
            errors.push(ValidationError::new(
                format!("fields[{index}].name"),
                format!("Field name must not exceed {MAX_FIELD_NAME} characters"),
            ));
            continue;
        }
        if !seen.insert(name.to_ascii_lowercase()) {
            errors.push(
                ValidationError::new(
                    format!("fields[{index}].name"),
                    format!("Duplicate field name '{name}'"),
                )
                .with_attempted(name),
            );
            continue;
        }

        let order = match object.get("order") {
            None | Some(Value::Null) => index as i64,
            Some(value) => match value.as_i64() {
                Some(order) => order,
                None => {
                    errors.push(ValidationError::new(
                        format!("fields[{index}].order"),
                        "Order must be an integer",
                    ));
                    continue;
                }
            },
        };

        let mut value = object.get("value").cloned().unwrap_or(Value::Null);
        if is_secret_field_name(name) && value.as_str() == Some(MASKED_SECRET) {
            let preserved = existing.and_then(|existing| {
                existing
                    .iter()
                    .find(|field| field.name.eq_ignore_ascii_case(name))
                    .and_then(|field| match &field.value {
                        Value::String(stored) if !stored.is_empty() => {
                            Some(Value::String(stored.clone()))
                        }
                        _ => None,
                    })
            });
            match preserved {
                Some(stored) => value = stored,
                None => {
                    errors.push(ValidationError::new(
                        format!("fields[{index}].value"),
                        format!("Field '{name}' requires a value"),
                    ));
                    continue;
                }
            }
        }

        fields.push(IndexerField {
            order,
            name: name.to_string(),
            value,
        });
    }

    if errors.is_empty() {
        Ok(fields)
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_field_names_are_detected_case_insensitively() {
        for name in [
            "apiKey",
            "apikey",
            "password",
            "passWord",
            "token",
            "accessToken",
            "secret",
            "clientSecret",
        ] {
            assert!(is_secret_field_name(name), "{name} should be secret");
        }
        for name in ["baseUrl", "apiPath", "categories", "name"] {
            assert!(!is_secret_field_name(name), "{name} should not be secret");
        }
    }
}
