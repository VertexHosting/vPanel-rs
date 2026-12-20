use serde::{Deserialize, Serialize};

use std::collections::BTreeMap;
use std::net::IpAddr;
use std::num::NonZeroU32;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Filter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vnode_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
    pub personal: bool,
    pub favorites: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Summary {
    pub id: String,
    pub name: String,
    pub kind: Option<String>,
    pub is_favorite: bool,
    pub maintenance: bool,
    pub suspended: bool,
    pub workspace_id: Option<String>,
    pub workspace_name: Option<String>,
    pub permissions: Option<String>,
    pub can_move: bool,
    pub admin: Option<AdminInfo>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Page {
    pub instances: Vec<Summary>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AdminInfo {
    pub vnode_id: String,
    pub label: String,
    pub remote_id: String,
    pub owner_id: Option<String>,
    pub username: Option<String>,
    pub owner_name: Option<String>,
    pub can_view_workspace: bool,
}

#[derive(Clone, Serialize)]
pub struct Create {
    // Provide a location for automatic placement, or a node for explicit creation.
    // When calling create_on, the node ID goes in the path instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vnode_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_vnode_id: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub kind: String,
    pub image: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub architecture: Option<String>,
    pub start: bool,
    pub cpu: NonZeroU32,
    pub memory_mib: NonZeroU32,
    pub disk_mib: NonZeroU32,
    pub networking: NetworkInput,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provisioning: Option<Instructions>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Import {
    pub remote_id: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Proposal {
    pub vnode_id: String,
    pub label: String,
    pub score: u8,
    pub networking: NetworkInput,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum Destination {
    Workspace { workspace_id: String },
    User { owner_id: String },
}

#[derive(Clone, Debug, Deserialize)]
pub struct Status {
    pub id: String,
    pub status: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct InstanceInfo {
    pub id: String,
    pub name: Option<String>,
    pub incus_name: String,
    pub status: String,
    pub instance: Option<Details>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ResourcePatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_mib: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_mib: Option<u64>,
}

#[derive(Clone, Default, Serialize)]
pub struct Exec {
    pub command: Vec<String>,
    pub stdin: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u16>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LogQuery {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines: Option<u16>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct TerminalSize {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cols: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<u16>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CommandOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub truncated: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AgentStatus {
    pub state: String,
    pub version: Option<String>,
    pub protocol: Option<u32>,
}

#[derive(Clone, Deserialize)]
pub struct Application {
    pub id: String,
    pub primary: Option<bool>,
    pub config: ApplicationConfig,
    pub status: Option<ApplicationStatus>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ApplicationConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub working_directory: String,
    pub environment: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shutdown: Option<Shutdown>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shutdown {
    pub timeout_seconds: u16,
    pub signal: StopSignal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stdin: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StopSignal {
    Term,
    Int,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApplicationStatus {
    pub state: String,
    pub exit_code: Option<i32>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct InstallationStatus {
    pub menu_import: Option<String>,
    pub blueprint: BlueprintReference,
    pub application_id: Option<String>,
    pub attempt: String,
    pub state: String,
    pub stage: String,
    pub output: String,
    pub truncated: bool,
    pub message: Option<String>,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlueprintReference {
    pub identifier: String,
    pub version: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Slot {
    pub id: String,
    pub name: String,
    pub storage_engine: String,
    pub max_bytes: i64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Backup {
    pub slot_id: String,
    pub id: String,
    pub name: String,
    pub application_id: Option<String>,
    pub created_at: String,
    pub state: String,
    pub size_bytes: i64,
    pub sha256: Option<String>,
    pub skipped: i64,
    pub message: Option<String>,
    pub restore_path: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SlotConfig {
    pub name: String,
    pub storage_engine: String,
    pub max_bytes: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct CreateBackup {
    pub slot_id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<String>,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BackupItem {
    #[serde(flatten)]
    pub entry: Backup,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Backups {
    pub slots: Vec<Slot>,
    pub storage_engines: Vec<String>,
    pub max_bytes: u64,
    pub backups: Vec<BackupItem>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct FileLocation {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    pub overwrite: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Entry {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub mode: String,
    pub size_bytes: u64,
    pub uid: u32,
    pub gid: u32,
    pub modified_at: i64,
}

#[derive(Clone, Debug, Serialize, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Create,
    Mkdir,
    Move,
    Copy,
    Chmod,
    Delete,
    Compress,
    Extract,
}

#[derive(Clone, Debug, Serialize)]
pub struct FileOperation {
    pub action: Action,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    pub overwrite: bool,
    pub recursive: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InterfaceInput {
    pub name: String,
    pub network: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv4: Option<AddressInput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv6: Option<AddressInput>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AddressInput {
    pub pool: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<IpAddr>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PortInput {
    pub name: String,
    /// Public address returned by placement. Omit for manual forwards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<crate::vnodes::Protocol>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interface: Option<String>,
    pub guest_port: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_address: Option<IpAddr>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u16>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Stats {
    pub sampled_at_ms: u64,
    pub id: String,
    pub instance: crate::vnodes::Guest,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Files {
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Text {
    pub text: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Written {
    pub bytes: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BackupJob {
    pub id: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Attempt {
    pub attempt: String,
    pub menu_import: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Networking {
    pub interfaces: Vec<crate::vnodes::Assignment>,
    pub ports: Vec<crate::vnodes::Assignment>,
    pub creation: Option<String>,
    pub creation_error: Option<String>,
    pub incus_devices: Option<Devices>,
}

/// Leave both lists empty to avoid requesting explicit network permissions.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct NetworkInput {
    #[serde(default)]
    pub automatic: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub interfaces: Vec<InterfaceInput>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ports: Vec<PortInput>,
}

impl NetworkInput {
    pub fn automatic() -> Self {
        Self {
            automatic: true,
            ..Self::default()
        }
    }
}

impl Create {
    /// Pin the reviewed node and public ports for the next location-based create request.
    pub fn confirm_placement(&mut self, proposal: Proposal) {
        self.expected_vnode_id = Some(proposal.vnode_id);
        self.networking = proposal.networking;
    }
}

/// Already resolved provisioning instructions. Leave these out for .vbp installs.
#[derive(Clone, Serialize)]
pub struct Instructions {
    pub blueprint: BlueprintReference,
    pub installation: Option<Installation>,
    pub application: Option<ResolvedApplication>,
}

#[derive(Clone, Default, Serialize)]
pub struct Installation {
    pub script: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shell: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u32>,
    pub environment: BTreeMap<String, String>,
    pub assets: Vec<InstallAsset>,
}

#[derive(Clone, Serialize)]
pub struct InstallAsset {
    pub path: String,
    pub data_base64: String,
}

#[derive(Clone, Default, Serialize)]
pub struct ResolvedApplication {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub working_directory: String,
    pub user: Option<String>,
    pub group: Option<String>,
    pub environment: BTreeMap<String, String>,
    pub stop_command: Option<String>,
    pub start_automatically: bool,
}

pub type Devices = BTreeMap<String, BTreeMap<String, String>>;

#[derive(Clone, Debug, Deserialize)]
pub struct Details {
    pub name: String,
    pub status: String,
    pub status_code: u16,
    #[serde(rename = "type")]
    pub kind: String,
    pub architecture: String,
    pub description: String,
    pub created_at: String,
    pub last_used_at: String,
    pub ephemeral: bool,
    pub profiles: Option<Vec<String>>,
    pub config: Option<BTreeMap<String, String>>,
    pub expanded_config: Option<BTreeMap<String, String>>,
    pub devices: Option<Devices>,
    pub expanded_devices: Option<Devices>,
}
