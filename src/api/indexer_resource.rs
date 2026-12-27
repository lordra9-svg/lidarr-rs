use serde::Serialize;
use serde_json::{Value, json};

use crate::models::{Indexer, IndexerField};
use crate::services::indexers::{MASKED_SECRET, has_non_empty_value, is_secret_field_name};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexerResource {
    pub id: i64,
    pub name: String,
    pub fields: Vec<IndexerField>,
    pub implementation_name: String,
    pub implementation: String,
    pub config_contract: String,
    pub info_link: String,
    pub tags: Vec<i64>,
    pub presets: Vec<Value>,
    pub enable_rss: bool,
    pub enable_automatic_search: bool,
    pub enable_interactive_search: bool,
    pub supports_rss: bool,
    pub supports_search: bool,
    pub protocol: String,
    pub priority: i64,
    pub download_client_id: i64,
    pub added: String,
}

impl IndexerResource {
    pub fn from_indexer(indexer: &Indexer) -> Self {
        Self {
            id: indexer.id,
            name: indexer.name.clone(),
            fields: mask_fields(&indexer.fields),
            implementation_name: indexer.implementation.clone(),
            implementation: indexer.implementation.clone(),
            config_contract: indexer.config_contract.clone(),
            info_link: String::new(),
            tags: indexer.tags.clone(),
            presets: Vec::new(),
            enable_rss: indexer.enable_rss,
            enable_automatic_search: indexer.enable_automatic_search,
            enable_interactive_search: indexer.enable_interactive_search,
            supports_rss: true,
            supports_search: true,
            protocol: protocol_for(&indexer.implementation, &indexer.config_contract).to_string(),
            priority: indexer.priority,
            download_client_id: indexer.download_client_id,
            added: indexer.added.clone(),
        }
    }
}

pub fn schema_templates() -> Vec<IndexerResource> {
    vec![
        template("Newznab", "NewznabSettings", "usenet"),
        template("Torznab", "TorznabSettings", "torrent"),
    ]
}

fn template(implementation: &str, config_contract: &str, protocol: &str) -> IndexerResource {
    let fields = vec![
        IndexerField {
            order: 0,
            name: "baseUrl".to_string(),
            value: json!(""),
        },
        IndexerField {
            order: 1,
            name: "apiPath".to_string(),
            value: json!("/api"),
        },
        IndexerField {
            order: 2,
            name: "apiKey".to_string(),
            value: json!(""),
        },
        IndexerField {
            order: 3,
            name: "categories".to_string(),
            value: json!([]),
        },
    ];

    IndexerResource {
        id: 0,
        name: implementation.to_string(),
        fields: mask_fields(&fields),
        implementation_name: implementation.to_string(),
        implementation: implementation.to_string(),
        config_contract: config_contract.to_string(),
        info_link: String::new(),
        tags: Vec::new(),
        presets: Vec::new(),
        enable_rss: true,
        enable_automatic_search: true,
        enable_interactive_search: true,
        supports_rss: true,
        supports_search: true,
        protocol: protocol.to_string(),
        priority: 25,
        download_client_id: 0,
        added: String::new(),
    }
}

pub(crate) fn mask_fields(fields: &[IndexerField]) -> Vec<IndexerField> {
    fields
        .iter()
        .map(|field| {
            let should_mask =
                is_secret_field_name(&field.name) && has_non_empty_value(&field.value);
            if should_mask {
                IndexerField {
                    order: field.order,
                    name: field.name.clone(),
                    value: Value::String(MASKED_SECRET.to_string()),
                }
            } else {
                field.clone()
            }
        })
        .collect()
}

fn protocol_for(implementation: &str, config_contract: &str) -> &'static str {
    if implementation.eq_ignore_ascii_case("torznab") {
        return "torrent";
    }
    if implementation.eq_ignore_ascii_case("newznab") {
        return "usenet";
    }
    if config_contract.to_ascii_lowercase().contains("torznab") {
        return "torrent";
    }
    "usenet"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masking_leaves_empty_and_non_secret_values_unchanged() {
        let fields = vec![
            IndexerField {
                order: 0,
                name: "baseUrl".to_string(),
                value: json!("http://example.invalid/"),
            },
            IndexerField {
                order: 1,
                name: "apiKey".to_string(),
                value: json!("supersecret"),
            },
            IndexerField {
                order: 2,
                name: "password".to_string(),
                value: json!(""),
            },
            IndexerField {
                order: 3,
                name: "api_key".to_string(),
                value: json!(12345),
            },
            IndexerField {
                order: 4,
                name: "api-key".to_string(),
                value: json!({"nested": true}),
            },
            IndexerField {
                order: 5,
                name: "token".to_string(),
                value: Value::Null,
            },
        ];

        let masked = mask_fields(&fields);
        assert_eq!(masked[0].value, json!("http://example.invalid/"));
        assert_eq!(masked[1].value, json!(MASKED_SECRET));
        assert_eq!(masked[2].value, json!(""));
        assert_eq!(masked[3].value, json!(MASKED_SECRET));
        assert_eq!(masked[4].value, json!(MASKED_SECRET));
        assert_eq!(masked[5].value, Value::Null);
    }
}
