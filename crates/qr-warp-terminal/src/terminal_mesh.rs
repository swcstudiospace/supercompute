//! `060_applications/60_warp-speed/src/collaboration/terminal-mesh.jl`:
//! the two-terminal collaboration mesh.
//!
//! CONFIGURATION EXTERNALISATION (design §6.1 W3 note): the Julia source
//! hard-coded the two terminals' network addresses as literals. Those
//! literals are NOT carried into this crate — not in code, tests or
//! comments. Peer addresses come from [`MeshConfig`], populated from the
//! environment variables `WARP_MESH_PEER_A_ADDR` / `WARP_MESH_PEER_B_ADDR`
//! (or supplied programmatically), defaulting to the placeholder
//! `"unconfigured"` so a deployment must configure them explicitly.
//!
//! WebSocket transport (HTTP.jl/WebSockets) and the CUDA shared GPU
//! buffer become the [`MeshTransport`] trait with an in-memory
//! implementation; GPU allocation is tracked as fractions, as in the
//! source's allocation arithmetic.

use qr_warp_revenue::ConsciousnessLevel;
use std::collections::BTreeMap;

/// Terminal identifiers from the source (names, not addresses).
pub const TERMINAL_A: &str = "warp-speed-o";
pub const TERMINAL_B: &str = "warp-speed-r";
/// GPU server label from the source (a label, not an address).
pub const GPU_SERVER_LABEL: &str = "l40s-180-us-west-or-1";
/// Julia `COLLABORATION_BONUS` — 25% bonus for dual operations.
pub const COLLABORATION_BONUS: f64 = 1.25;

/// Julia `CONSCIOUSNESS_MULTIPLIERS` for the mesh (note: this table
/// differs from `qr-warp-revenue`'s consciousness factors — both are
/// ported as written in their own sources).
pub fn mesh_consciousness_multiplier(level: ConsciousnessLevel) -> f64 {
    match level {
        ConsciousnessLevel::Alpha => 1.0,
        ConsciousnessLevel::Beta => 5.0,
        ConsciousnessLevel::Gamma => 10.0,
        ConsciousnessLevel::Delta => 20.0,
        ConsciousnessLevel::Omega => 35.0,
    }
}

/// Mesh configuration with externalised peer addresses.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshConfig {
    pub peer_a_addr: String,
    pub peer_b_addr: String,
    pub gpu_server_label: String,
    pub sync_frequency_ms: i64,
}

impl MeshConfig {
    /// Placeholder defaults: addresses must be configured before use.
    pub fn placeholder() -> Self {
        MeshConfig {
            peer_a_addr: "unconfigured".into(),
            peer_b_addr: "unconfigured".into(),
            gpu_server_label: GPU_SERVER_LABEL.into(),
            sync_frequency_ms: 100,
        }
    }
    /// Read configuration from an environment lookup (injectable for tests).
    pub fn from_env(lookup: impl Fn(&str) -> Option<String>) -> Self {
        let mut cfg = Self::placeholder();
        if let Some(v) = lookup("WARP_MESH_PEER_A_ADDR") {
            cfg.peer_a_addr = v;
        }
        if let Some(v) = lookup("WARP_MESH_PEER_B_ADDR") {
            cfg.peer_b_addr = v;
        }
        if let Some(v) = lookup("WARP_MESH_GPU_SERVER") {
            cfg.gpu_server_label = v;
        }
        cfg
    }
    pub fn from_process_env() -> Self {
        Self::from_env(|k| std::env::var(k).ok())
    }
    /// True when both peer addresses have been configured.
    pub fn is_configured(&self) -> bool {
        self.peer_a_addr != "unconfigured" && self.peer_b_addr != "unconfigured"
    }
    pub fn addr_for(&self, terminal_id: &str) -> Option<&str> {
        match terminal_id {
            TERMINAL_A => Some(&self.peer_a_addr),
            TERMINAL_B => Some(&self.peer_b_addr),
            _ => None,
        }
    }
}

/// Julia `TerminalState`. `ip` becomes `addr`, sourced from [`MeshConfig`].
#[derive(Debug, Clone, PartialEq)]
pub struct TerminalState {
    pub id: String,
    pub addr: String,
    pub consciousness: ConsciousnessLevel,
    pub etd_rate: f64,
    pub gpu_allocation: f64,
    pub quantum_coherence: f64,
    pub is_connected: bool,
    pub last_heartbeat_epoch: i64,
    pub visual_fidelity: BTreeMap<String, serde_json::Value>,
}

/// Transport surface replacing the source's WebSocket connections.
pub trait MeshTransport {
    fn send(
        &mut self,
        terminal_id: &str,
        message: &BTreeMap<String, serde_json::Value>,
    ) -> Result<(), String>;
}

/// In-memory transport recording sent messages (used by tests and by any
/// embedding that has not wired a real socket yet — it does not pretend
/// to be a network).
#[derive(Debug, Default)]
pub struct InMemoryTransport {
    pub sent: Vec<(String, BTreeMap<String, serde_json::Value>)>,
}
impl MeshTransport for InMemoryTransport {
    fn send(
        &mut self,
        terminal_id: &str,
        message: &BTreeMap<String, serde_json::Value>,
    ) -> Result<(), String> {
        self.sent.push((terminal_id.to_string(), message.clone()));
        Ok(())
    }
}

/// Julia `CollaborationMesh`. The CUDA shared-GPU array becomes the
/// total GPU fraction bookkeeping in [`CollaborationMesh::gpu_pool`].
#[derive(Debug, Clone, PartialEq)]
pub struct CollaborationMesh {
    pub terminals: BTreeMap<String, TerminalState>,
    pub collaboration_active: bool,
    pub sync_frequency_ms: i64,
    pub visual_sync: bool,
    pub gpu_pool: f64,
    pub config: MeshConfig,
}

/// Julia `initialize_collaboration_mesh()`: both terminals start
/// disconnected, GPU split evenly, coherence 0.9, sync 100 ms.
pub fn initialize_collaboration_mesh(config: MeshConfig) -> CollaborationMesh {
    let mut terminals = BTreeMap::new();
    for (id, level) in [
        (TERMINAL_A, ConsciousnessLevel::Omega),
        (TERMINAL_B, ConsciousnessLevel::Gamma),
    ] {
        terminals.insert(
            id.to_string(),
            TerminalState {
                id: id.to_string(),
                addr: config.addr_for(id).unwrap_or("unconfigured").to_string(),
                consciousness: level,
                etd_rate: 0.0,
                gpu_allocation: 0.5,
                quantum_coherence: 0.9,
                is_connected: false,
                last_heartbeat_epoch: 0,
                visual_fidelity: BTreeMap::new(),
            },
        );
    }
    CollaborationMesh {
        terminals,
        collaboration_active: false,
        sync_frequency_ms: config.sync_frequency_ms,
        visual_sync: true,
        gpu_pool: 1.0,
        config,
    }
}

/// Julia `connect_terminals!`: marks a terminal connected and activates
/// collaboration when both are connected.
pub fn connect_terminal(mesh: &mut CollaborationMesh, terminal_id: &str, now_epoch: i64) -> bool {
    match mesh.terminals.get_mut(terminal_id) {
        None => false,
        Some(t) => {
            t.is_connected = true;
            t.last_heartbeat_epoch = now_epoch;
            mesh.collaboration_active = mesh.terminals.values().all(|t| t.is_connected);
            true
        }
    }
}

/// Julia `handle_disconnection`: the surviving terminal takes over the
/// full GPU pool and collaboration deactivates.
pub fn handle_disconnection(mesh: &mut CollaborationMesh, disconnected_terminal: &str) {
    if let Some(t) = mesh.terminals.get_mut(disconnected_terminal) {
        t.is_connected = false;
        t.gpu_allocation = 0.0;
    }
    mesh.collaboration_active = false;
    for (id, t) in mesh.terminals.iter_mut() {
        if id != disconnected_terminal && t.is_connected {
            t.gpu_allocation = mesh.gpu_pool;
        }
    }
}

/// Julia `handle_gpu_reallocation!`: grant up to the free pool; returns
/// the granted fraction.
pub fn handle_gpu_reallocation(
    mesh: &mut CollaborationMesh,
    requesting_terminal: &str,
    requested: f64,
) -> f64 {
    let used_by_others: f64 = mesh
        .terminals
        .iter()
        .filter(|(id, _)| id.as_str() != requesting_terminal)
        .map(|(_, t)| t.gpu_allocation)
        .sum();
    let grant = requested.min((mesh.gpu_pool - used_by_others).max(0.0));
    if let Some(t) = mesh.terminals.get_mut(requesting_terminal) {
        t.gpu_allocation = grant;
    }
    grant
}

/// Julia `rebalance_gpu_allocation!`: equal split among connected terminals.
pub fn rebalance_gpu_allocation(mesh: &mut CollaborationMesh) {
    let connected: Vec<String> = mesh
        .terminals
        .values()
        .filter(|t| t.is_connected)
        .map(|t| t.id.clone())
        .collect();
    if connected.is_empty() {
        return;
    }
    let share = mesh.gpu_pool / connected.len() as f64;
    for id in connected {
        if let Some(t) = mesh.terminals.get_mut(&id) {
            t.gpu_allocation = share;
        }
    }
}

/// Julia `update_quantum_coherence!`: clamps to [0, 1].
pub fn update_quantum_coherence(mesh: &mut CollaborationMesh, terminal_id: &str, coherence: f64) {
    if let Some(t) = mesh.terminals.get_mut(terminal_id) {
        t.quantum_coherence = coherence.clamp(0.0, 1.0);
    }
}

/// Julia `update_shared_state!`: combined ETD rate is the sum of terminal
/// rates weighted by consciousness multipliers, times the collaboration
/// bonus when active — the mesh's shared-state arithmetic.
pub fn combined_etd_rate(mesh: &CollaborationMesh) -> f64 {
    let sum: f64 = mesh
        .terminals
        .values()
        .filter(|t| t.is_connected)
        .map(|t| t.etd_rate * mesh_consciousness_multiplier(t.consciousness))
        .sum();
    if mesh.collaboration_active {
        sum * COLLABORATION_BONUS
    } else {
        sum
    }
}

/// Julia `broadcast_to_terminals`: sends through the transport to every
/// connected terminal; returns how many received it.
pub fn broadcast_to_terminals(
    mesh: &CollaborationMesh,
    transport: &mut dyn MeshTransport,
    message: &BTreeMap<String, serde_json::Value>,
) -> usize {
    let mut delivered = 0;
    for t in mesh.terminals.values() {
        if t.is_connected && transport.send(&t.id, message).is_ok() {
            delivered += 1;
        }
    }
    delivered
}

/// Julia `monitor_terminal_health!`: terminals whose heartbeat is older
/// than `timeout_secs` are reported (and disconnected by the caller if
/// desired — the source's handler did both; here the report is pure).
pub fn stale_terminals(mesh: &CollaborationMesh, now_epoch: i64, timeout_secs: i64) -> Vec<String> {
    mesh.terminals
        .values()
        .filter(|t| t.is_connected && now_epoch - t.last_heartbeat_epoch > timeout_secs)
        .map(|t| t.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn configured() -> MeshConfig {
        MeshConfig::from_env(|k| match k {
            "WARP_MESH_PEER_A_ADDR" => Some("peer-a.example.internal".into()),
            "WARP_MESH_PEER_B_ADDR" => Some("peer-b.example.internal".into()),
            _ => None,
        })
    }

    #[test]
    fn addresses_come_from_config_not_literals() {
        let cfg = configured();
        assert!(cfg.is_configured());
        assert_eq!(cfg.addr_for(TERMINAL_A), Some("peer-a.example.internal"));
        let placeholder = MeshConfig::placeholder();
        assert!(!placeholder.is_configured());
        assert_eq!(placeholder.peer_a_addr, "unconfigured");
    }

    #[test]
    fn connect_both_activates_collaboration() {
        let mut mesh = initialize_collaboration_mesh(configured());
        assert!(!mesh.collaboration_active);
        connect_terminal(&mut mesh, TERMINAL_A, 100);
        assert!(!mesh.collaboration_active);
        connect_terminal(&mut mesh, TERMINAL_B, 100);
        assert!(mesh.collaboration_active);
        assert_eq!(mesh.terminals[TERMINAL_A].addr, "peer-a.example.internal");
    }

    #[test]
    fn disconnection_hands_gpu_to_survivor() {
        let mut mesh = initialize_collaboration_mesh(configured());
        connect_terminal(&mut mesh, TERMINAL_A, 0);
        connect_terminal(&mut mesh, TERMINAL_B, 0);
        handle_disconnection(&mut mesh, TERMINAL_B);
        assert!(!mesh.collaboration_active);
        assert_eq!(mesh.terminals[TERMINAL_A].gpu_allocation, 1.0);
        assert_eq!(mesh.terminals[TERMINAL_B].gpu_allocation, 0.0);
    }

    #[test]
    fn gpu_reallocation_respects_pool() {
        let mut mesh = initialize_collaboration_mesh(configured());
        connect_terminal(&mut mesh, TERMINAL_A, 0);
        connect_terminal(&mut mesh, TERMINAL_B, 0);
        // B holds 0.5, so A can take at most 0.5.
        assert_eq!(handle_gpu_reallocation(&mut mesh, TERMINAL_A, 0.9), 0.5);
        rebalance_gpu_allocation(&mut mesh);
        assert_eq!(mesh.terminals[TERMINAL_A].gpu_allocation, 0.5);
    }

    #[test]
    fn combined_rate_applies_bonus_only_when_active() {
        let mut mesh = initialize_collaboration_mesh(configured());
        connect_terminal(&mut mesh, TERMINAL_A, 0);
        mesh.terminals.get_mut(TERMINAL_A).unwrap().etd_rate = 2.0;
        // Only A connected: 2.0 * OMEGA 35 = 70, no bonus.
        assert_eq!(combined_etd_rate(&mesh), 70.0);
        connect_terminal(&mut mesh, TERMINAL_B, 0);
        assert_eq!(combined_etd_rate(&mesh), 70.0 * COLLABORATION_BONUS);
    }

    #[test]
    fn broadcast_and_staleness() {
        let mut mesh = initialize_collaboration_mesh(configured());
        connect_terminal(&mut mesh, TERMINAL_A, 0);
        let mut transport = InMemoryTransport::default();
        let mut msg = BTreeMap::new();
        msg.insert("type".into(), serde_json::json!("sync"));
        assert_eq!(broadcast_to_terminals(&mesh, &mut transport, &msg), 1);
        assert_eq!(
            stale_terminals(&mesh, 1000, 60),
            vec![TERMINAL_A.to_string()]
        );
    }
}
