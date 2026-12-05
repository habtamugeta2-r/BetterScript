#![allow(clippy::result_large_err)]

//! BetterScript Post-Browser Platform Runtime Environment (`bs-platform`).
//!
//! Architectural replacement for the fragmented multi-process web browser stack:
//! - [`store::ContentStore`]: SHA-256 content-addressed `.bsc` code deduplication (`Arc<ExecutableUnit>`)
//! - [`capsule::Capsule`]: Capability-attenuated, fuel/heap-budgeted isolated capsules with hibernation
//! - [`ipc::ServiceBus`]: Typed, zero-serialization in-memory IPC enforcing `Secret<T>` non-interference
//! - [`workspace::PlatformWorkspace`]: Unified spatial hit-testing, atomic event transactions,
//!   incremental dirty-rect rasterization, and bounded parent-child surface composition

pub mod capsule;
pub mod ipc;
pub mod planner;
pub mod store;
pub mod wire;
pub mod workspace;

pub use capsule::{
    attenuate_caps, bridge_scene, Capsule, CapsuleLifecycle, CapsuleMemoryFootprint,
    CapsuleRenderMetrics, CapsuleSpec, CapsuleStateSnapshot, EmbeddedSurface,
};
pub use ipc::{ChannelEnvelope, ChannelPolicy, ServiceBus, TypedChannel};
pub use planner::{
    plan_unit_components, select_render_strategy, AppRenderProfile, DeviceProfile, RenderStrategy,
    StrategyDecision,
};
pub use store::{ContentStore, ContentStoreStats, StoredUnit};
pub use wire::{apply_patches_to_scene, read_frame, write_frame, WireMessage};
pub use workspace::{InteractionResult, PlatformWorkspace, WorkspaceMemoryStats};
