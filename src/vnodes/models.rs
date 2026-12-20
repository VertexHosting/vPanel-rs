use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::IpAddr;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Filter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maintenance_mode: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct VNode {
    pub health: Option<Health>,
    pub load_score: Option<u8>,
    pub placement_score: Option<u8>,
    pub load_offset: i16,
    pub accepts_deployments: bool,
    pub location_accepts_deployments: bool,
    pub id: String,
    pub location_id: String,
    pub label: String,
    pub description: Option<String>,
    pub endpoint: String,
    pub maintenance_mode: bool,
    pub created_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Page {
    pub vnodes: Vec<VNode>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Default, Serialize)]
pub struct Create {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepts_deployments: Option<bool>,
    pub location_id: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub endpoint: String,
    pub api_token: String,
    pub maintenance_mode: bool,
    pub load_offset: i16,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Update {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepts_deployments: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load_offset: Option<i16>,
    /// Omit with None, clear with Some(None), or set with Some(Some(value)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Health {
    pub checked_at: String,
    pub status: String,
    pub ping_ms: Option<u64>,
    pub api_ms: Option<u64>,
    pub ping_error: Option<Failure>,
    pub api_error: Option<Failure>,
    pub sampled_at_ms: Option<u64>,
    pub inventory_available: bool,
    pub storage_available: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Reading {
    pub checked_at: String,
    pub sampled_at_ms: Option<u64>,
    pub status: String,
    pub load_score: Option<u8>,
    pub cpu: Option<f64>,
    pub memory: Option<f64>,
    pub storage: Option<f64>,
    pub pool_used_bytes: Option<u64>,
    pub pool_disk_bytes: Option<u64>,
    pub pool_disk_partial: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Report {
    pub health: Health,
    pub load_offset: i16,
    pub placement_score: Option<u8>,
    pub sample: Option<HostSample>,
    pub history: Vec<Reading>,
}

#[derive(Clone, Debug, Deserialize, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    Dns,
    Address,
    Connection,
    Timeout,
    Unauthorized,
    Endpoint,
    Unavailable,
    InvalidResponse,
    Unconfirmed,
    WriteTimeout,
}

#[derive(Clone, Debug, Deserialize)]
pub struct HostSample {
    pub sampled_at_ms: u64,
    pub host: Host,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Host {
    pub cpu: Cpu,
    pub memory: Space,
    pub storage: Storage,
    pub uptime_seconds: Option<u64>,
    pub load: Option<Load>,
    pub load_average: Option<[f64; 3]>,
    pub network: Option<BTreeMap<String, Traffic>>,
    pub instances: Option<Inventory>,
    pub provisioning: Option<Capacity>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Load {
    pub score: u8,
    pub cpu: u8,
    pub memory: u8,
    pub disk: u8,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Cpu {
    pub model: Option<String>,
    pub architecture: String,
    pub physical_cores: Option<u64>,
    pub logical_cores: Option<u64>,
    pub utilization_percent: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Space {
    pub total_bytes: Option<u64>,
    pub used_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Storage {
    pub pool: String,
    pub pool_used_bytes: Option<u64>,
    pub pool_sampled_at_ms: Option<u64>,
    #[serde(flatten)]
    pub space: Space,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Traffic {
    pub received_bytes_total: u64,
    pub transmitted_bytes_total: u64,
    pub received_bytes_per_second: Option<f64>,
    pub transmitted_bytes_per_second: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Inventory {
    pub total: u64,
    pub running: u64,
    pub unknown: u64,
    pub allocated: Resources,
    pub usage: Resources,
    pub missing_limits: Counts,
    pub measured: Counts,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Counts {
    pub cpu: u64,
    pub memory: u64,
    pub disk: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Resources {
    pub cpu_cores: Option<f64>,
    pub memory_bytes: Option<u64>,
    pub disk_bytes: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Capacity {
    #[serde(flatten)]
    pub resources: Resources,
    pub limits_complete: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GuestSample {
    pub sampled_at_ms: u64,
    pub instances: BTreeMap<String, Guest>,
    #[serde(default)]
    pub registrations: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Guest {
    pub status: Option<String>,
    pub kind: Option<String>,
    pub uptime_seconds: Option<u64>,
    pub cpu_limit_cores: Option<u64>,
    pub cpu_usage_ns_total: Option<u64>,
    pub cpu_percent: Option<f64>,
    pub memory_used_bytes: Option<u64>,
    pub memory_limit_bytes: Option<u64>,
    pub disk_pool: Option<String>,
    pub disk_used_bytes: Option<u64>,
    pub disk_limit_bytes: Option<u64>,
    pub disk_io: Option<BTreeMap<String, DiskIo>>,
    pub network: Option<BTreeMap<String, Traffic>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DiskIo {
    pub read_bytes_total: Option<u64>,
    pub written_bytes_total: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Pools {
    pub ip_pools: Vec<AddressPool>,
    pub port_pools: Vec<PortPool>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AddressRange {
    pub first: IpAddr,
    pub last: IpAddr,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AddressPool {
    pub addresses: Vec<AddressRange>,
    pub reserved: Vec<AddressRange>,
    pub name: String,
    pub network: String,
    pub public: bool,
    pub assigned: u64,
    pub available: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PortPool {
    pub ports: Vec<PortRange>,
    pub reserved: Vec<PortRange>,
    pub name: String,
    pub network: String,
    pub protocol: String,
    pub listen_address: String,
    pub public_address: Option<String>,
    pub assigned: u64,
    pub available_count: u64,
    pub available: Vec<PortRange>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PortRange {
    pub start: u16,
    pub end: u16,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Bridge {
    pub name: String,
    pub owned: bool,
    pub state: String,
    pub network: Option<Network>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Network {
    #[serde(rename = "type")]
    pub kind: String,
    pub managed: bool,
    pub description: String,
    pub addressing: Addressing,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Addressing {
    pub dns_mode: Option<String>,
    pub dns_domain: Option<String>,
    pub dns_nameservers: Option<String>,
    pub dhcp6_enabled: Option<String>,
    pub dhcp4_enabled: Option<String>,
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
    pub dhcp4: Option<String>,
    pub dhcp6: Option<String>,
    pub nat4: Option<String>,
    pub nat6: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct AliasInput {
    pub listen_address: IpAddr,
    pub public_address: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GuestNetwork {
    pub interfaces: Vec<Assignment>,
    pub ports: Vec<Assignment>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Assignment {
    pub name: String,
    pub device_key: Option<String>,
    pub device: Option<BTreeMap<String, String>>,
    pub request: Option<serde_json::Value>,
    pub display_name: Option<String>,
    pub network: String,
    pub state: String,
    pub addresses: Vec<Address>,
    pub port: Option<Forward>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Address {
    pub pool: String,
    pub address: IpAddr,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Forward {
    pub pool: Option<String>,
    pub network_interface: String,
    pub protocol: String,
    pub listen_address: String,
    pub public_address: Option<String>,
    pub target_address: IpAddr,
    pub public: Range,
    pub guest: Range,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Range {
    pub start: u16,
    pub end: u16,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AllocationPage {
    pub instances: Vec<AllocationGuest>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AllocationGuest {
    pub id: String,
    pub name: String,
    pub networking: Option<GuestNetwork>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct BridgeInput {
    pub name: String,
    pub description: String,
    /// None selects automatic addressing. Some(None) disables this family.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv6: Option<Option<Family>>,
    /// None selects automatic addressing. Some(None) disables this family.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv4: Option<Option<Family>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_domain: Option<String>,
    pub dns_mode: DnsMode,
    pub dns_nameservers: Vec<IpAddr>,
    pub blocked_destinations: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DnsMode {
    #[default]
    Managed,
    Dynamic,
    None,
}

#[derive(Clone, Debug, Serialize)]
pub struct Family {
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nat: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dhcp: Option<bool>,
    pub dhcp_ranges: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct AddressPoolInput {
    pub name: String,
    pub network: String,
    pub addresses: Vec<String>,
    pub reserved: Vec<String>,
    pub public: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct PortPoolInput {
    pub name: String,
    pub network: String,
    pub listen_address: IpAddr,
    pub protocol: Protocol,
    pub ports: Vec<Window>,
    pub reserved: Vec<Window>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Tcp,
    Udp,
}

#[derive(Clone, Debug, Serialize)]
pub struct Window {
    pub start: u16,
    pub end: u16,
}

pub type Aliases = BTreeMap<String, String>;

#[derive(Debug, Clone, Deserialize)]
pub struct Reconciled {
    pub pass_completed: bool,
}
