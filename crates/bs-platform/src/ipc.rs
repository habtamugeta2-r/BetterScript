//! Policy-enforced in-memory typed channels and service bus.
//!
//! Replaces browser `postMessage(JSON.stringify(...))` + CORS with direct typed
//! [`Value`] transfer between isolated capsules, enforcing schema contracts and
//! BetterScript `Secret<T>` non-interference boundaries (`F-501`).

use std::collections::{BTreeMap, VecDeque};

use bs_diagnostics::{BsError, BsResult};
use bs_ir::value::Value;

/// Policy governing messages sent on a [`TypedChannel`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelPolicy {
    /// Expected `Value::type_name()` or struct name (if `Some`).
    pub expected_type: Option<String>,
    /// Whether `Secret<T>` values may traverse this channel (requires explicit declassification when `false`).
    pub allow_secret: bool,
    /// Bounded queue depth for backpressure.
    pub max_queue: usize,
}

impl Default for ChannelPolicy {
    fn default() -> Self {
        Self {
            expected_type: None,
            allow_secret: false,
            max_queue: 64,
        }
    }
}

/// Envelope delivered between capsules.
#[derive(Debug, Clone)]
pub struct ChannelEnvelope {
    pub from_capsule: u64,
    pub service: String,
    pub payload: Value,
}

/// A single bounded, policy-checked in-memory channel owned by `owner_capsule`.
#[derive(Debug)]
pub struct TypedChannel {
    pub owner_capsule: u64,
    pub name: String,
    pub policy: ChannelPolicy,
    queue: VecDeque<ChannelEnvelope>,
    pub delivered_count: u64,
}

impl TypedChannel {
    pub fn new(owner_capsule: u64, name: impl Into<String>, policy: ChannelPolicy) -> Self {
        Self {
            owner_capsule,
            name: name.into(),
            policy,
            queue: VecDeque::new(),
            delivered_count: 0,
        }
    }

    /// Push a [`Value`] across capsule boundaries after type and confidentiality checks.
    pub fn send(&mut self, from_capsule: u64, payload: Value) -> BsResult<()> {
        if !self.policy.allow_secret && payload.contains_secret() {
            return Err(BsError::new(
                "F-501",
                format!(
                    "confidential Secret value cannot cross IPC channel '{}' without explicit declassification",
                    self.name
                ),
            ));
        }
        if let Some(expected) = &self.policy.expected_type {
            if !value_matches_type(&payload, expected) {
                return Err(BsError::new(
                    "IPC-TYPE-001",
                    format!(
                        "channel '{}' expects '{expected}', got '{}'",
                        self.name,
                        actual_type_label(&payload)
                    ),
                ));
            }
        }
        if self.queue.len() >= self.policy.max_queue.max(1) {
            return Err(BsError::new(
                "IPC-FULL-001",
                format!(
                    "channel '{}' queue full (max {})",
                    self.name, self.policy.max_queue
                ),
            ));
        }
        self.queue.push_back(ChannelEnvelope {
            from_capsule,
            service: self.name.clone(),
            payload,
        });
        Ok(())
    }

    pub fn recv(&mut self, caller_capsule: u64) -> BsResult<Option<ChannelEnvelope>> {
        if caller_capsule != self.owner_capsule {
            return Err(BsError::new(
                "E-401",
                format!(
                    "capsule #{caller_capsule} lacks receive authority on channel '{}' owned by #{}",
                    self.name, self.owner_capsule
                ),
            ));
        }
        let msg = self.queue.pop_front();
        if msg.is_some() {
            self.delivered_count += 1;
        }
        Ok(msg)
    }

    pub fn pending(&self) -> usize {
        self.queue.len()
    }
}

/// Workspace-wide typed service registry connecting isolated capsules.
#[derive(Debug, Default)]
pub struct ServiceBus {
    channels: BTreeMap<String, TypedChannel>,
}

impl ServiceBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(
        &mut self,
        owner_capsule: u64,
        service: impl Into<String>,
        policy: ChannelPolicy,
    ) -> BsResult<()> {
        let name = service.into();
        if let Some(existing) = self.channels.get(&name) {
            if existing.owner_capsule != owner_capsule {
                return Err(BsError::new(
                    "IPC-REG-001",
                    format!(
                        "service '{name}' already owned by capsule #{}",
                        existing.owner_capsule
                    ),
                ));
            }
        }
        self.channels
            .insert(name.clone(), TypedChannel::new(owner_capsule, name, policy));
        Ok(())
    }

    pub fn send(&mut self, from_capsule: u64, service: &str, payload: Value) -> BsResult<()> {
        let ch = self.channels.get_mut(service).ok_or_else(|| {
            BsError::new("IPC-404", format!("service '{service}' not registered"))
        })?;
        ch.send(from_capsule, payload)
    }

    pub fn recv(
        &mut self,
        caller_capsule: u64,
        service: &str,
    ) -> BsResult<Option<ChannelEnvelope>> {
        let ch = self.channels.get_mut(service).ok_or_else(|| {
            BsError::new("IPC-404", format!("service '{service}' not registered"))
        })?;
        ch.recv(caller_capsule)
    }

    pub fn unregister_capsule(&mut self, capsule_id: u64) {
        self.channels.retain(|_, ch| ch.owner_capsule != capsule_id);
    }

    pub fn service_names(&self) -> Vec<String> {
        self.channels.keys().cloned().collect()
    }
}

fn actual_type_label(val: &Value) -> String {
    match val {
        Value::Struct { name, .. } | Value::Enum { name, .. } => name.clone(),
        other => other.type_name().to_string(),
    }
}

fn value_matches_type(val: &Value, expected: &str) -> bool {
    let e = expected.trim();
    if e.is_empty() || e == "Any" || e == "_" {
        return true;
    }
    match val {
        Value::Struct { name, .. } | Value::Enum { name, .. } => name == e,
        _ => val.type_name() == e,
    }
}
