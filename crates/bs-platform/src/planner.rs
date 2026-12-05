//! Adaptive client/server execution and rendering strategy planner (`bs-platform`).
//!
//! Instead of forcing every page through heavyweight client hydration or chatty
//! HTML/JSON round-trips, the planner inspects a unit's compiled `.bsc` v4
//! [`ComponentRenderProfile`] + [`DeviceProfile`] + `ContentStore` cache state
//! and picks the optimal execution/rendering strategy per component.

use std::collections::{BTreeMap, BTreeSet};

use bs_ir::domain_ir::{ComponentRenderProfile, RenderHint};
use bs_ir::executable::ExecutableUnit;
use bs_ir::tir::TierLocus;

/// Execution and presentation strategy negotiated between server and client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderStrategy {
    /// Pure pre-evaluated scene graph streamed once; client allocates 0 VM state.
    StaticSnapshot = 0,
    /// Client runs `.bsc` reactive VM locally (0-byte code transfer on cache hit)
    /// and forwards remote `service` calls via BSWP RPC proxy.
    ClientReactive = 1,
    /// Stateful component runs on server; thin client streams pointer/input events
    /// and paints binary `RenderPatch` frames incrementally.
    ServerDeltaStream = 2,
    /// Immediate first paint from server `Scene` + compact `CapsuleStateSnapshot`
    /// with zero hydration; upgrades lazily to local `.bsc` reactive execution on interaction.
    SplitZeroHydration = 3,
}

impl RenderStrategy {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::StaticSnapshot),
            1 => Some(Self::ClientReactive),
            2 => Some(Self::ServerDeltaStream),
            3 => Some(Self::SplitZeroHydration),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::StaticSnapshot => "static-snapshot",
            Self::ClientReactive => "client-reactive",
            Self::ServerDeltaStream => "server-delta-stream",
            Self::SplitZeroHydration => "split-zero-hydration",
        }
    }
}

/// Capabilities, resource budgets, network link, and warm-cache inventory of a connecting client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceProfile {
    pub memory_budget_kb: u32,
    pub cpu_score: u16,
    pub rtt_ms: u16,
    pub bandwidth_kbps: u32,
    pub prefer_power_save: bool,
    pub supports_local_vm: bool,
    pub offline_capable: bool,
    pub cached_unit_hashes: BTreeSet<String>,
}

impl DeviceProfile {
    pub fn desktop() -> Self {
        Self {
            memory_budget_kb: 65_536,
            cpu_score: 100,
            rtt_ms: 5,
            bandwidth_kbps: 100_000,
            prefer_power_save: false,
            supports_local_vm: true,
            offline_capable: false,
            cached_unit_hashes: BTreeSet::new(),
        }
    }

    pub fn mobile_constrained() -> Self {
        Self {
            memory_budget_kb: 4_096,
            cpu_score: 45,
            rtt_ms: 60,
            bandwidth_kbps: 5_000,
            prefer_power_save: true,
            supports_local_vm: true,
            offline_capable: false,
            cached_unit_hashes: BTreeSet::new(),
        }
    }

    pub fn thin_terminal() -> Self {
        Self {
            memory_budget_kb: 256,
            cpu_score: 10,
            rtt_ms: 15,
            bandwidth_kbps: 20_000,
            prefer_power_save: true,
            supports_local_vm: false,
            offline_capable: false,
            cached_unit_hashes: BTreeSet::new(),
        }
    }

    pub fn offline_first() -> Self {
        Self {
            memory_budget_kb: 32_768,
            cpu_score: 80,
            rtt_ms: 120,
            bandwidth_kbps: 2_000,
            prefer_power_save: false,
            supports_local_vm: true,
            offline_capable: true,
            cached_unit_hashes: BTreeSet::new(),
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "desktop" => Some(Self::desktop()),
            "mobile" | "mobile-constrained" => Some(Self::mobile_constrained()),
            "thin" | "thin-terminal" | "terminal" => Some(Self::thin_terminal()),
            "offline" | "offline-first" => Some(Self::offline_first()),
            _ => None,
        }
    }

    pub fn with_cached_hash(mut self, hash: impl Into<String>) -> Self {
        self.cached_unit_hashes.insert(hash.into());
        self
    }
}

impl Default for DeviceProfile {
    fn default() -> Self {
        Self::desktop()
    }
}

/// Extracted renderability & placement profile for a compiled component or standalone unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppRenderProfile {
    pub unit_hash: String,
    pub component_name: Option<String>,
    pub raw_bsc_bytes: usize,
    pub is_pure_static: bool,
    pub has_events: bool,
    pub state_count: usize,
    pub derived_count: usize,
    pub view_node_count: usize,
    pub requires_server_state: bool,
    pub must_run_on_server: bool,
    pub uses_secret: bool,
    pub tier: TierLocus,
    pub render_hint: Option<RenderHint>,
    pub has_remote_services: bool,
    pub declared_caps: Vec<String>,
}

impl AppRenderProfile {
    /// Extract a planning profile from a compiled `.bsc` unit's embedded [`PartitionPlan`].
    pub fn from_unit(
        unit: &ExecutableUnit,
        component_name: Option<&str>,
        raw_bsc_bytes: usize,
        unit_hash: impl Into<String>,
    ) -> Self {
        let target_name = component_name.map(str::to_string).or_else(|| {
            unit.bundle
                .components
                .first()
                .map(|c| c.name.clone())
                .or_else(|| {
                    unit.bundle
                        .partition
                        .component_profiles
                        .keys()
                        .next()
                        .cloned()
                })
        });

        let profile: Option<&ComponentRenderProfile> = target_name
            .as_ref()
            .and_then(|name| unit.bundle.partition.component_profiles.get(name));

        let has_remote_services = !unit.bundle.partition.services.is_empty();

        match profile {
            Some(p) => {
                let has_server_only_cap = p.declared_caps.iter().any(|c| {
                    matches!(
                        c.as_str(),
                        "Storage" | "Identity" | "Deploy" | "Files" | "Fs" | "Process"
                    )
                });
                let must_run_on_server = p.uses_secret
                    || p.tier == TierLocus::Origin
                    || has_server_only_cap
                    || p.render_hint == Some(RenderHint::Server);
                Self {
                    unit_hash: unit_hash.into(),
                    component_name: Some(p.name.clone()),
                    raw_bsc_bytes,
                    is_pure_static: p.is_pure_static && !has_remote_services,
                    has_events: p.has_events,
                    state_count: p.state_count,
                    derived_count: p.derived_count,
                    view_node_count: p.view_node_count,
                    requires_server_state: p.requires_server_state,
                    must_run_on_server,
                    uses_secret: p.uses_secret,
                    tier: p.tier,
                    render_hint: p.render_hint,
                    has_remote_services,
                    declared_caps: p.declared_caps.clone(),
                }
            }
            None => {
                let has_views = !unit.bundle.views.is_empty();
                Self {
                    unit_hash: unit_hash.into(),
                    component_name: target_name,
                    raw_bsc_bytes,
                    is_pure_static: has_views && !has_remote_services,
                    has_events: false,
                    state_count: 0,
                    derived_count: 0,
                    view_node_count: unit.bundle.views.iter().map(|v| v.nodes.len()).sum(),
                    requires_server_state: has_remote_services,
                    must_run_on_server: false,
                    uses_secret: false,
                    tier: TierLocus::Client,
                    render_hint: None,
                    has_remote_services,
                    declared_caps: Vec::new(),
                }
            }
        }
    }
}

/// Output of the adaptive render planner, including analytical latency/memory estimates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrategyDecision {
    pub strategy: RenderStrategy,
    pub reason: String,
    pub estimated_transfer_bytes: usize,
    pub estimated_client_ram_kb: u32,
    pub estimated_interaction_rtt_ms: u16,
    pub hydration_avoided: bool,
    pub cache_hit: bool,
}

/// Choose the execution & presentation strategy for one component on a specific device.
pub fn select_render_strategy(
    app: &AppRenderProfile,
    device: &DeviceProfile,
    unit_hash: &str,
) -> StrategyDecision {
    let cache_hit = device.cached_unit_hashes.contains(unit_hash);
    let bsc_bytes = if cache_hit { 0 } else { app.raw_bsc_bytes };
    // Conservative binary scene/snapshot size estimate (~64B per scene node).
    let snapshot_bytes = (app.view_node_count.max(1) * 64) + (app.state_count * 24) + 64;
    let client_vm_kb = 512 + ((app.raw_bsc_bytes / 1024) as u32) + (app.view_node_count as u32 * 2);

    // 1. Security / server-authority boundary overrides everything.
    if app.must_run_on_server {
        let strategy = if app.has_events || app.state_count > 0 {
            RenderStrategy::ServerDeltaStream
        } else {
            RenderStrategy::StaticSnapshot
        };
        let reason = if app.uses_secret {
            "secret or non-declassifiable state pinned to server boundary"
        } else if app.tier == TierLocus::Origin {
            "component explicitly placed @server"
        } else if app.render_hint == Some(RenderHint::Server) {
            "component annotated @render(server)"
        } else {
            "component uses server-only capability"
        };
        return StrategyDecision {
            strategy,
            reason: reason.to_string(),
            estimated_transfer_bytes: snapshot_bytes,
            estimated_client_ram_kb: 48,
            estimated_interaction_rtt_ms: if strategy == RenderStrategy::ServerDeltaStream {
                device.rtt_ms
            } else {
                0
            },
            hydration_avoided: true,
            cache_hit,
        };
    }

    // 2. Device lacks a local VM or memory headroom.
    if !device.supports_local_vm || device.memory_budget_kb < 512 {
        let strategy = if app.is_pure_static || (!app.has_events && app.state_count == 0) {
            RenderStrategy::StaticSnapshot
        } else {
            RenderStrategy::ServerDeltaStream
        };
        return StrategyDecision {
            strategy,
            reason: "thin/low-memory client delegates execution to server delta stream".to_string(),
            estimated_transfer_bytes: snapshot_bytes,
            estimated_client_ram_kb: 32,
            estimated_interaction_rtt_ms: if strategy == RenderStrategy::ServerDeltaStream {
                device.rtt_ms
            } else {
                0
            },
            hydration_avoided: true,
            cache_hit,
        };
    }

    // 3. Respect explicit @render(...) hint when safe.
    if let Some(hint) = app.render_hint {
        match hint {
            RenderHint::Static if !app.has_events && app.state_count == 0 => {
                return decision_static(snapshot_bytes, cache_hit, "honoring @render(static)");
            }
            RenderHint::Server => {
                return StrategyDecision {
                    strategy: RenderStrategy::ServerDeltaStream,
                    reason: "honoring @render(server)".to_string(),
                    estimated_transfer_bytes: snapshot_bytes,
                    estimated_client_ram_kb: 48,
                    estimated_interaction_rtt_ms: device.rtt_ms,
                    hydration_avoided: true,
                    cache_hit,
                };
            }
            RenderHint::Client => {
                return decision_client(
                    app,
                    bsc_bytes,
                    client_vm_kb,
                    cache_hit,
                    "honoring @render(client)",
                );
            }
            RenderHint::Split => {
                return decision_split(app, snapshot_bytes, cache_hit, "honoring @render(split)");
            }
            RenderHint::Adaptive | RenderHint::Static => {}
        }
    }

    // 4. Adaptive planner across device/link/cache dimensions.
    if app.is_pure_static || (!app.has_events && app.state_count == 0 && !app.has_remote_services) {
        return decision_static(
            snapshot_bytes,
            cache_hit,
            "pure static view rendered once as binary snapshot with zero VM allocation",
        );
    }

    if device.offline_capable || cache_hit {
        let reason = if cache_hit {
            "warm ContentStore cache hit yields 0-byte .bsc transfer and 0ms local interaction"
        } else {
            "offline-capable device boots full local reactive VM"
        };
        return decision_client(app, bsc_bytes, client_vm_kb, cache_hit, reason);
    }

    // Cold network interactive decision: compare ServerDeltaStream vs SplitZeroHydration vs ClientReactive.
    if device.memory_budget_kb < 2_048 || device.cpu_score < 20 {
        return StrategyDecision {
            strategy: RenderStrategy::ServerDeltaStream,
            reason: "constrained RAM/CPU keeps reactive VM server-side and streams binary patches"
                .to_string(),
            estimated_transfer_bytes: snapshot_bytes,
            estimated_client_ram_kb: 64,
            estimated_interaction_rtt_ms: device.rtt_ms,
            hydration_avoided: true,
            cache_hit: false,
        };
    }

    let cold_transfer_ms = (app.raw_bsc_bytes as u32)
        .saturating_mul(8)
        .checked_div(device.bandwidth_kbps)
        .unwrap_or(u32::MAX);

    if device.prefer_power_save || device.rtt_ms >= 25 || cold_transfer_ms >= 10 {
        return decision_split(
            app,
            snapshot_bytes,
            false,
            "cold/power-constrained link renders initial snapshot immediately and defers VM boot until interaction",
        );
    }

    decision_client(
        app,
        bsc_bytes,
        client_vm_kb,
        false,
        "low-latency high-memory client boots local .bsc reactive VM directly",
    )
}

fn decision_static(snapshot_bytes: usize, cache_hit: bool, reason: &str) -> StrategyDecision {
    StrategyDecision {
        strategy: RenderStrategy::StaticSnapshot,
        reason: reason.to_string(),
        estimated_transfer_bytes: snapshot_bytes,
        estimated_client_ram_kb: 32,
        estimated_interaction_rtt_ms: 0,
        hydration_avoided: true,
        cache_hit,
    }
}

fn decision_client(
    app: &AppRenderProfile,
    bsc_bytes: usize,
    client_vm_kb: u32,
    cache_hit: bool,
    reason: &str,
) -> StrategyDecision {
    StrategyDecision {
        strategy: RenderStrategy::ClientReactive,
        reason: reason.to_string(),
        estimated_transfer_bytes: bsc_bytes,
        estimated_client_ram_kb: client_vm_kb,
        estimated_interaction_rtt_ms: if app.has_remote_services { 1 } else { 0 },
        hydration_avoided: true,
        cache_hit,
    }
}

fn decision_split(
    app: &AppRenderProfile,
    snapshot_bytes: usize,
    cache_hit: bool,
    reason: &str,
) -> StrategyDecision {
    let _ = app;
    StrategyDecision {
        strategy: RenderStrategy::SplitZeroHydration,
        reason: reason.to_string(),
        estimated_transfer_bytes: snapshot_bytes,
        estimated_client_ram_kb: 64,
        estimated_interaction_rtt_ms: 0,
        hydration_avoided: true,
        cache_hit,
    }
}

/// Compute independent per-component strategy decisions for every component in a unit.
pub fn plan_unit_components(
    unit: &ExecutableUnit,
    raw_bsc_bytes: usize,
    unit_hash: &str,
    device: &DeviceProfile,
) -> BTreeMap<String, StrategyDecision> {
    let mut plan = BTreeMap::new();
    for comp in &unit.bundle.components {
        let profile = AppRenderProfile::from_unit(unit, Some(&comp.name), raw_bsc_bytes, unit_hash);
        plan.insert(
            comp.name.clone(),
            select_render_strategy(&profile, device, unit_hash),
        );
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use bs_ir::executable::write_unit;
    use bs_ir::lower::lower_source;
    use bs_syntax::parser::Parser;
    use bs_util::hash::sha256_hex;

    fn compile(src: &str) -> (ExecutableUnit, String, usize) {
        let prog = Parser::parse_source(src).expect("parse");
        let unit = lower_source(&prog).expect("lower");
        let bytes = write_unit(&unit).expect("write");
        let hash = sha256_hex(&bytes);
        (unit, hash, bytes.len())
    }

    #[test]
    fn planner_selects_optimal_strategy_across_apps_and_devices() {
        let static_src =
            "component Hero:\n    view:\n        column:\n            text \"Static banner\"\n";
        let (u_static, h_static, len_static) = compile(static_src);
        let prof_static =
            AppRenderProfile::from_unit(&u_static, Some("Hero"), len_static, &h_static);
        let d_static = select_render_strategy(&prof_static, &DeviceProfile::desktop(), &h_static);
        assert_eq!(d_static.strategy, RenderStrategy::StaticSnapshot);

        let interactive_src = r#"
component Counter:
    logic:
        state count: i64 = 0
        fn inc():
            count = count + 1
    view:
        column:
            text "Count: {count}"
            button on:click=inc():
                text "+"
"#;
        let (u_int, h_int, len_int) = compile(interactive_src);
        let prof_int = AppRenderProfile::from_unit(&u_int, Some("Counter"), len_int, &h_int);

        assert_eq!(
            select_render_strategy(&prof_int, &DeviceProfile::thin_terminal(), &h_int).strategy,
            RenderStrategy::ServerDeltaStream
        );
        assert_eq!(
            select_render_strategy(&prof_int, &DeviceProfile::mobile_constrained(), &h_int)
                .strategy,
            RenderStrategy::SplitZeroHydration
        );
        let warm_mobile = DeviceProfile::mobile_constrained().with_cached_hash(&h_int);
        let warm_decision = select_render_strategy(&prof_int, &warm_mobile, &h_int);
        assert_eq!(warm_decision.strategy, RenderStrategy::ClientReactive);
        assert_eq!(warm_decision.estimated_transfer_bytes, 0);
        assert!(warm_decision.cache_hit);

        assert_eq!(
            select_render_strategy(&prof_int, &DeviceProfile::desktop(), &h_int).strategy,
            RenderStrategy::ClientReactive
        );
    }

    #[test]
    fn planner_pins_secret_and_server_components_to_server_boundary() {
        let src = r#"
@server
component AdminPanel:
    logic:
        state token: i64 = 1
        fn rotate():
            token = token + 1
    view:
        button on:click=rotate():
            text "Rotate {token}"
"#;
        let (unit, hash, len) = compile(src);
        let prof = AppRenderProfile::from_unit(&unit, Some("AdminPanel"), len, &hash);
        assert!(prof.must_run_on_server);
        let decision = select_render_strategy(&prof, &DeviceProfile::desktop(), &hash);
        assert_eq!(decision.strategy, RenderStrategy::ServerDeltaStream);
    }
}
