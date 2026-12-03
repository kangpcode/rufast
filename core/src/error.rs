//! Unified error model for Rufast.
//!
//! `RufastError` maps to HTTP status codes, Tauri IPC serializable errors,
//! and a Laravel-style 422 JSON body.

use serde::Serialize;
use thiserror::Error;
use validator::ValidationErrors;

/// Application-wide error type.
#[derive(Debug, Error)]
pub enum RufastError {
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("unauthorized")]
    Unauthorized,
    #[error("forbidden")]
    Forbidden,
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("validation failed")]
    Validation {
        message: String,
        errors: serde_json::Value,
    },
    #[error("too many requests")]
    TooManyRequests,
    #[error("internal error")]
    Internal(String),
    #[error("database error: {0}")]
    Database(String),
}

impl RufastError {
    pub fn validation(errors: ValidationErrors) -> Self {
        let mut map = serde_json::Map::new();
        for (field, errs) in errors.field_errors() {
            let msgs: Vec<String> = errs
                .iter()
                .map(|e| {
                    e.message
                        .as_ref()
                        .map(|m| m.to_string())
                        .unwrap_or_else(|| format!("The {} field is invalid.", field))
                })
                .collect();
            map.insert(
                field.to_string(),
                serde_json::Value::Array(msgs.into_iter().map(serde_json::Value::String).collect()),
            );
        }
        Self::Validation {
            message: "The given data was invalid.".to_string(),
            errors: serde_json::Value::Object(map),
        }
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        Self::Internal(msg.into())
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }

    /// HTTP status code.
    pub fn status_code(&self) -> u16 {
        match self {
            Self::BadRequest(_) => 400,
            Self::Unauthorized => 401,
            Self::Forbidden => 403,
            Self::NotFound(_) => 404,
            Self::Conflict(_) => 409,
            Self::Validation { .. } => 422,
            Self::TooManyRequests => 429,
            Self::Internal(_) | Self::Database(_) => 500,
        }
    }

    /// Machine-readable error code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::BadRequest(_) => "bad_request",
            Self::Unauthorized => "unauthorized",
            Self::Forbidden => "forbidden",
            Self::NotFound(_) => "not_found",
            Self::Conflict(_) => "conflict",
            Self::Validation { .. } => "validation_failed",
            Self::TooManyRequests => "too_many_requests",
            Self::Internal(_) => "internal_error",
            Self::Database(_) => "database_error",
        }
    }

    /// Convert to the Laravel-style JSON body.
    pub fn to_json(&self, request_id: &str) -> serde_json::Value {
        let (message, errors) = match self {
            Self::Validation { message, errors } => (message.clone(), errors.clone()),
            Self::Internal(_) | Self::Database(_) => {
                // Do not leak internal details in production-style output.
                ("Server error.".to_string(), serde_json::Value::Null)
            }
            other => (other.to_string(), serde_json::Value::Null),
        };
        serde_json::json!({
            "message": message,
            "code": self.code(),
            "errors": errors,
            "request_id": request_id,
        })
    }
}

/// Serializable error for Tauri IPC / Mobile.
#[derive(Debug, Serialize)]
pub struct IpcError {
    pub message: String,
    pub code: String,
    pub errors: serde_json::Value,
    pub request_id: String,
    pub status: u16,
}

impl IpcError {
    /// Build an IPC error carrying the originating request id.
    pub fn new(e: &RufastError, request_id: impl Into<String>) -> Self {
        let mut ipc = IpcError::from(e);
        ipc.request_id = request_id.into();
        ipc
    }
}

impl From<&RufastError> for IpcError {
    fn from(e: &RufastError) -> Self {
        let (message, errors) = match e {
            RufastError::Validation { message, errors } => (message.clone(), errors.clone()),
            RufastError::Internal(_) | RufastError::Database(_) => {
                ("Server error.".to_string(), serde_json::Value::Null)
            }
            other => (other.to_string(), serde_json::Value::Null),
        };
        Self {
            message,
            code: e.code().to_string(),
            errors,
            request_id: String::new(),
            status: e.status_code(),
        }
    }
}

impl From<RufastError> for IpcError {
    fn from(e: RufastError) -> Self {
        IpcError::from(&e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use validator::Validate;

    #[derive(Debug, Validate)]
    struct SampleInput {
        #[validate(email)]
        email: String,
        #[validate(length(min = 3))]
        name: String,
    }

    #[test]
    fn validation_error_maps_to_422_json() {
        let input = SampleInput {
            email: "not-an-email".to_string(),
            name: "ab".to_string(),
        };
        let verr = input.validate().unwrap_err();
        let err = RufastError::validation(verr);
        assert_eq!(err.status_code(), 422);
        assert_eq!(err.code(), "validation_failed");
        let json = err.to_json("req-123");
        assert_eq!(json["message"], "The given data was invalid.");
        assert_eq!(json["code"], "validation_failed");
        assert_eq!(json["request_id"], "req-123");
        let errors = &json["errors"];
        assert!(errors["email"].is_array());
        assert!(errors["name"].is_array());
    }

    #[test]
    fn internal_error_does_not_leak() {
        let err = RufastError::Internal("secret db password".to_string());
        let json = err.to_json("r");
        assert_eq!(json["message"], "Server error.");
        assert!(!json["message"].as_str().unwrap().contains("secret"));
    }
}
