//! Async Rust client for the vPanel v1 API.
//!
//! Start with [VPanel::new] for an API key or session token, or [VPanel::public]
//! to read public settings and sign in. Use [VPanel::instances] for the admin
//! inventory and [VPanel::my_instances] for personal and workspace access.
//! Check [ApiResponse::status] for accepted, asynchronous operations.

mod errors;
mod package;
mod panel;
mod response;
mod socket;

/// Permission catalog, roles, audit events and help.
pub mod access;
/// Signed-in profile and sessions.
pub mod account;
/// Sign-in, registration, verification and password recovery.
pub mod auth;
/// Blueprint library, editor and installation inputs.
pub mod blueprints;
/// Public configuration, presets, email and frontend URL.
pub mod config;
/// Instance inventory, guest operations, live sockets and backups.
pub mod instances;
/// Panel and personal API key management.
pub mod keys;
/// Deployment locations and the public directory.
pub mod locations;
/// Instance and application menus.
pub mod menus;
/// Theme library, editor and assets.
pub mod themes;
/// User administration.
pub mod users;
/// vNode inventory, monitoring and networking.
pub mod vnodes;
/// Invitations, memberships and permission overrides.
pub mod workspaces;

pub use errors::Error;
pub use instances::Instances;
pub use package::{PackageFiles, Upload};
pub use panel::{VPanel, Version};
pub use response::{ApiResponse, ApiResult};
pub use socket::Socket;
pub use tokio_tungstenite::tungstenite::Message;

#[derive(Clone, Default, Debug, serde::Serialize)]
pub struct Pagination {
    pub before: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Clone, Default, Debug, serde::Serialize)]
pub struct Search {
    pub before: Option<String>,
    pub limit: Option<i64>,
    pub q: Option<String>,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct Deleted {
    pub deleted: bool,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct Complete {
    pub complete: bool,
}
