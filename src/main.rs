//! GAAIUS AI Grants Module
//! Advanced, modular, production-grade grants management for AI blockchain ecosystems

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};
use thiserror::Error;
use tracing::{info, error};
use async_trait::async_trait;

#[derive(Debug, Error)]
pub enum GrantsError {
    #[error("Grant not found: {0}")]
    GrantNotFound(String),
    #[error("Application not found: {0}")]
    ApplicationNotFound(String),
    #[error("Invalid request: {0}")]
    InvalidRequest(String),
    #[error("Internal error: {0}")]
    Internal(String),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Grant {
    pub grant_id: String,
    pub title: String,
    pub description: String,
    pub amount: u64,
    pub open: bool,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GrantApplication {
    pub application_id: String,
    pub grant_id: String,
    pub applicant: String,
    pub proposal: String,
    pub status: ApplicationStatus,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum ApplicationStatus {
    Pending,
    Approved,
    Rejected,
    Funded,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GrantsEvent {
    pub event_type: String,
    pub details: serde_json::Value,
}

#[async_trait]
pub trait GrantsManager: Send + Sync {
    async fn list_grants(&self) -> Vec<Grant>;
    async fn create_grant(&self, grant: Grant) -> Result<(), GrantsError>;
    async fn apply_for_grant(&self, application: GrantApplication) -> Result<(), GrantsError>;
    async fn review_application(&self, application_id: &str, approve: bool) -> Result<GrantsEvent, GrantsError>;
}

pub struct InMemoryGrantsManager {
    grants: Arc<RwLock<HashMap<String, Grant>>>,
    applications: Arc<RwLock<HashMap<String, GrantApplication>>>,
    funded: Arc<RwLock<HashSet<String>>>,
}

impl InMemoryGrantsManager {
    pub fn new() -> Self {
        Self {
            grants: Arc::new(RwLock::new(HashMap::new())),
            applications: Arc::new(RwLock::new(HashMap::new())),
            funded: Arc::new(RwLock::new(HashSet::new())),
        }
    }
}

#[async_trait]
impl GrantsManager for InMemoryGrantsManager {
    async fn list_grants(&self) -> Vec<Grant> {
        self.grants.read().await.values().cloned().collect()
    }
    async fn create_grant(&self, grant: Grant) -> Result<(), GrantsError> {
        info!("Creating grant: {}", grant.grant_id);
        self.grants.write().await.insert(grant.grant_id.clone(), grant);
        Ok(())
    }
    async fn apply_for_grant(&self, application: GrantApplication) -> Result<(), GrantsError> {
        info!("Applying for grant: {}", application.grant_id);
        self.applications.write().await.insert(application.application_id.clone(), application);
        Ok(())
    }
    async fn review_application(&self, application_id: &str, approve: bool) -> Result<GrantsEvent, GrantsError> {
        let mut applications = self.applications.write().await;
        let app = applications.get_mut(application_id).ok_or(GrantsError::ApplicationNotFound(application_id.to_string()))?;
        if approve {
            app.status = ApplicationStatus::Approved;
            Ok(GrantsEvent {
                event_type: "ApplicationApproved".to_string(),
                details: serde_json::json!({
                    "application_id": application_id,
                    "grant_id": app.grant_id,
                    "applicant": app.applicant,
                }),
            })
        } else {
            app.status = ApplicationStatus::Rejected;
            Ok(GrantsEvent {
                event_type: "ApplicationRejected".to_string(),
                details: serde_json::json!({
                    "application_id": application_id,
                    "grant_id": app.grant_id,
                    "applicant": app.applicant,
                }),
            })
        }
    }
}

#[tokio::main]
pub async fn main() {
    tracing_subscriber::fmt::init();
    let manager = InMemoryGrantsManager::new();
    let grant = Grant {
        grant_id: "grant-1".to_string(),
        title: "AI Research Grant".to_string(),
        description: "Funding for advanced AI research".to_string(),
        amount: 100_000,
        open: true,
        metadata: serde_json::json!({"field": "AI"}),
    };
    let application = GrantApplication {
        application_id: "app-1".to_string(),
        grant_id: "grant-1".to_string(),
        applicant: "alice".to_string(),
        proposal: "AI for good".to_string(),
        status: ApplicationStatus::Pending,
        metadata: serde_json::json!({"cv": "PhD"}),
    };
    manager.create_grant(grant).await.unwrap();
    manager.apply_for_grant(application).await.unwrap();
    match manager.review_application("app-1", true).await {
        Ok(event) => info!("Grants event: {:?}", event),
        Err(e) => error!("Grants error: {}", e),
    }
}
