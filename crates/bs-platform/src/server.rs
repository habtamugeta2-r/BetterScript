//! Unified BetterScript TCP application server (`bs serve` / [`PlatformServer`]).
//!
//! Serves `.bsc` units from a shared [`ContentStore`], runs authoritative `service`s
//! and `store`s in capability-granted server runtimes, negotiates optimal per-client
//! [`RenderStrategy`] via BSWP v1, streams binary `RenderPatch` deltas for thin clients,
//! and emits zero-hydration snapshots for split clients.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

use bs_check::check_program_with_file;
use bs_diagnostics::{BsError, BsResult, Span};
use bs_ir::bytecode::CompiledDecl;
use bs_ir::executable::{write_unit, ExecutableUnit};
use bs_ir::lower::lower_source;
use bs_runtime::scene::Scene;
use bs_runtime::{eval_unit, Runtime, ServiceProxyFn};
use bs_syntax::parser::Parser;
use bs_util::hash::sha256_hex;

use crate::capsule::{capture_snapshot, Capsule, CapsuleSpec};
use crate::planner::{
    select_render_strategy, AppRenderProfile, DeviceProfile, RenderStrategy, StrategyDecision,
};
use crate::store::ContentStore;
use crate::wire::{
    decode_message_payload, encode_message_payload, read_raw_frame, write_raw_frame, WireMessage,
    BSWP_HEADER_LEN,
};

/// Live server wire & execution telemetry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServerStats {
    pub connections: u64,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub bytes_saved_by_cache: u64,
    pub service_calls: u64,
    pub delta_events: u64,
    pub strategy_counts: BTreeMap<String, u64>,
}

/// Host application server holding compiled `.bsc` units and bound TCP listener.
pub struct PlatformServer {
    listener: TcpListener,
    addr: SocketAddr,
    store: ContentStore,
    app_hashes: BTreeMap<String, String>,
    raw_units: BTreeMap<String, Vec<u8>>,
    default_app: Option<String>,
    server_caps: BTreeSet<String>,
    working_dir: PathBuf,
}

impl PlatformServer {
    pub fn bind(addr: &str) -> BsResult<Self> {
        let listener = TcpListener::bind(addr)
            .map_err(|e| BsError::new("PLAT-NET-001", format!("bind '{addr}' failed: {e}")))?;
        let local_addr = listener
            .local_addr()
            .map_err(|e| BsError::new("PLAT-NET-001", format!("local_addr failed: {e}")))?;
        let server_caps = ["Console", "Storage", "Net", "Audit", "Crypto", "Time", "Ui"]
            .into_iter()
            .map(str::to_string)
            .collect();
        Ok(Self {
            listener,
            addr: local_addr,
            store: ContentStore::new(),
            app_hashes: BTreeMap::new(),
            raw_units: BTreeMap::new(),
            default_app: None,
            server_caps,
            working_dir: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        })
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn with_server_caps(
        mut self,
        caps: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.server_caps = caps.into_iter().map(Into::into).collect();
        self
    }

    pub fn install_source(
        &mut self,
        app_name: impl Into<String>,
        src: &str,
        file: Option<&Path>,
    ) -> BsResult<(String, usize)> {
        let prog = Parser::parse_source(src)?;
        let check = check_program_with_file(&prog, file);
        if let Some(first) = check.diagnostics.errors().first() {
            return Err((*first).clone());
        }
        let unit = lower_source(&prog)?;
        self.install_unit(app_name, &unit)
    }

    pub fn install_bytes(
        &mut self,
        app_name: impl Into<String>,
        bytes: &[u8],
    ) -> BsResult<(String, usize)> {
        let name = app_name.into();
        let (hash, _) = self.store.install_bytes(bytes)?;
        self.raw_units.insert(hash.clone(), bytes.to_vec());
        if self.default_app.is_none() {
            self.default_app = Some(name.clone());
        }
        self.app_hashes.insert(name, hash.clone());
        Ok((hash, bytes.len()))
    }

    pub fn install_unit(
        &mut self,
        app_name: impl Into<String>,
        unit: &ExecutableUnit,
    ) -> BsResult<(String, usize)> {
        let bytes = write_unit(unit)?;
        let len = bytes.len();
        let _hash = sha256_hex(&bytes);
        self.install_bytes(app_name, &bytes).map(|(h, _)| (h, len))
    }

    pub fn plan_for(
        &self,
        app_name: Option<&str>,
        component: Option<&str>,
        device: &DeviceProfile,
    ) -> BsResult<StrategyDecision> {
        let (hash, raw, unit) = self.resolve_app(app_name)?;
        let prof = AppRenderProfile::from_unit(&unit, component, raw.len(), &hash);
        Ok(select_render_strategy(&prof, device, &hash))
    }

    pub fn default_app_hash(&self) -> Option<&str> {
        self.default_app
            .as_ref()
            .and_then(|n| self.app_hashes.get(n))
            .map(String::as_str)
    }

    pub fn raw_bytes_for_hash(&self, hash: &str) -> Option<&[u8]> {
        self.raw_units.get(hash).map(Vec::as_slice)
    }

    fn resolve_app(
        &self,
        app_name: Option<&str>,
    ) -> BsResult<(String, Vec<u8>, Arc<ExecutableUnit>)> {
        let name = match app_name {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => self
                .default_app
                .clone()
                .ok_or_else(|| BsError::new("PLAT-NET-002", "no applications hosted on server"))?,
        };
        let hash = self
            .app_hashes
            .get(&name)
            .ok_or_else(|| BsError::new("PLAT-NET-003", format!("unknown app '{name}'")))?;
        let raw = self
            .raw_units
            .get(hash)
            .ok_or_else(|| BsError::new("PLAT-STORE-001", format!("unit '{hash}' missing")))?
            .clone();
        let unit = self.store.require(hash)?;
        Ok((hash.clone(), raw, unit))
    }

    /// Spawn the actor runtime + TCP accept loop on background threads.
    pub fn spawn_serving(self) -> BsResult<ServerHandle> {
        let addr = self.addr;
        let listener = self.listener;
        let shutdown = Arc::new(AtomicBool::new(false));
        let (cmd_tx, cmd_rx) = mpsc::channel::<ActorCmd>();

        let mut actor = ServerActor {
            store: self.store,
            app_hashes: self.app_hashes,
            raw_units: self.raw_units,
            default_app: self.default_app,
            server_caps: self.server_caps,
            working_dir: self.working_dir,
            stats: ServerStats::default(),
            service_hosts: BTreeMap::new(),
            sessions: BTreeMap::new(),
            conn_apps: BTreeMap::new(),
            next_capsule_id: 1,
        };

        let actor_thread = thread::Builder::new()
            .name("bs-platform-server-actor".into())
            .spawn(move || actor.run(cmd_rx))
            .map_err(|e| BsError::new("PLAT-NET-004", format!("spawn actor failed: {e}")))?;

        let shutdown_accept = Arc::clone(&shutdown);
        let tx_accept = cmd_tx.clone();
        let accept_thread = thread::Builder::new()
            .name("bs-platform-server-accept".into())
            .spawn(move || {
                let next_conn = AtomicU64::new(1);
                for stream_res in listener.incoming() {
                    if shutdown_accept.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(stream) = stream_res else {
                        continue;
                    };
                    if shutdown_accept.load(Ordering::SeqCst) {
                        break;
                    }
                    let conn_id = next_conn.fetch_add(1, Ordering::Relaxed);
                    let tx_conn = tx_accept.clone();
                    let sd_conn = Arc::clone(&shutdown_accept);
                    let _ = thread::Builder::new()
                        .name(format!("bs-platform-conn-{conn_id}"))
                        .spawn(move || handle_tcp_connection(conn_id, stream, tx_conn, sd_conn));
                }
            })
            .map_err(|e| BsError::new("PLAT-NET-004", format!("spawn accept failed: {e}")))?;

        Ok(ServerHandle {
            addr,
            shutdown,
            cmd_tx,
            accept_thread: Some(accept_thread),
            actor_thread: Some(actor_thread),
        })
    }
}

/// Owned handle to a running background [`PlatformServer`]; shuts down cleanly on `shutdown()` or `Drop`.
pub struct ServerHandle {
    addr: SocketAddr,
    shutdown: Arc<AtomicBool>,
    cmd_tx: mpsc::Sender<ActorCmd>,
    accept_thread: Option<thread::JoinHandle<()>>,
    actor_thread: Option<thread::JoinHandle<()>>,
}

impl ServerHandle {
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn stats(&self) -> ServerStats {
        let (tx, rx) = mpsc::channel();
        if self.cmd_tx.send(ActorCmd::QueryStats { reply: tx }).is_ok() {
            if let Ok(stats) = rx.recv_timeout(Duration::from_secs(2)) {
                return stats;
            }
        }
        ServerStats::default()
    }

    pub fn shutdown(mut self) {
        self.stop_inner();
    }

    fn stop_inner(&mut self) {
        if self.shutdown.swap(true, Ordering::SeqCst) {
            return;
        }
        // Wake blocking `TcpListener::incoming()` deterministically with zero sleep polling.
        let _ = TcpStream::connect(self.addr);
        if let Some(h) = self.accept_thread.take() {
            let _ = h.join();
        }
        let _ = self.cmd_tx.send(ActorCmd::Shutdown);
        if let Some(h) = self.actor_thread.take() {
            let _ = h.join();
        }
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        self.stop_inner();
    }
}

enum ActorCmd {
    HandleWire {
        conn_id: u64,
        tag: u8,
        payload: Vec<u8>,
        wire_bytes_in: usize,
        reply: mpsc::Sender<BsResult<(u8, Vec<u8>)>>,
    },
    Disconnect {
        conn_id: u64,
    },
    QueryStats {
        reply: mpsc::Sender<ServerStats>,
    },
    Shutdown,
}

fn handle_tcp_connection(
    conn_id: u64,
    mut stream: TcpStream,
    tx: mpsc::Sender<ActorCmd>,
    shutdown: Arc<AtomicBool>,
) {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(40)));
    while !shutdown.load(Ordering::SeqCst) {
        match read_raw_frame(&mut stream) {
            Ok((seq, tag, payload, wire_bytes_in)) => {
                let (reply_tx, reply_rx) = mpsc::channel();
                if tx
                    .send(ActorCmd::HandleWire {
                        conn_id,
                        tag,
                        payload,
                        wire_bytes_in,
                        reply: reply_tx,
                    })
                    .is_err()
                {
                    break;
                }
                let Ok(res) = reply_rx.recv() else {
                    break;
                };
                match res {
                    Ok((resp_tag, resp_payload)) => {
                        if write_raw_frame(&mut stream, seq, resp_tag, &resp_payload).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
            Err(e)
                if e.message.contains("WouldBlock")
                    || e.message.contains("TimedOut")
                    || e.message.contains("Resource temporarily unavailable")
                    || e.message.contains("timed out") =>
            {
                let _ = ErrorKind::WouldBlock;
                continue;
            }
            Err(_) => break,
        }
    }
    let _ = tx.send(ActorCmd::Disconnect { conn_id });
}

struct ServerDeltaSession {
    unit_hash: String,
    capsule: Capsule,
}

struct ServerActor {
    store: ContentStore,
    app_hashes: BTreeMap<String, String>,
    raw_units: BTreeMap<String, Vec<u8>>,
    default_app: Option<String>,
    server_caps: BTreeSet<String>,
    working_dir: PathBuf,
    stats: ServerStats,
    service_hosts: BTreeMap<String, Rc<RefCell<Runtime>>>,
    sessions: BTreeMap<u64, ServerDeltaSession>,
    conn_apps: BTreeMap<u64, String>,
    next_capsule_id: u64,
}

impl ServerActor {
    fn run(&mut self, rx: mpsc::Receiver<ActorCmd>) {
        while let Ok(cmd) = rx.recv() {
            match cmd {
                ActorCmd::HandleWire {
                    conn_id,
                    tag,
                    payload,
                    wire_bytes_in,
                    reply,
                } => {
                    self.stats.bytes_received += wire_bytes_in as u64;
                    let res = self.process_wire(conn_id, tag, &payload);
                    if let Ok((_, ref out_bytes)) = res {
                        self.stats.bytes_sent += (BSWP_HEADER_LEN + out_bytes.len()) as u64;
                    }
                    let _ = reply.send(res);
                }
                ActorCmd::Disconnect { conn_id } => {
                    self.sessions.remove(&conn_id);
                    self.conn_apps.remove(&conn_id);
                }
                ActorCmd::QueryStats { reply } => {
                    let _ = reply.send(self.stats.clone());
                }
                ActorCmd::Shutdown => break,
            }
        }
    }

    fn process_wire(&mut self, conn_id: u64, tag: u8, payload: &[u8]) -> BsResult<(u8, Vec<u8>)> {
        let msg = decode_message_payload(tag, payload)?;
        let resp = match msg {
            WireMessage::ClientHello {
                app_name,
                component,
                device,
                viewport_w,
                viewport_h,
            } => self.handle_client_hello(conn_id, &app_name, component, &device, viewport_w, viewport_h)?,
            WireMessage::FetchUnitReq { unit_hash } => {
                let bytes = self.raw_units.get(&unit_hash).cloned();
                let error = if bytes.is_none() {
                    Some(format!("unit '{unit_hash}' not found on server"))
                } else {
                    None
                };
                WireMessage::UnitBytesResp {
                    unit_hash,
                    bsc_bytes: bytes,
                    error,
                }
            }
            WireMessage::InputEventReq {
                path,
                hook,
                payload,
            } => self.handle_input_event(conn_id, &path, &hook, payload),
            WireMessage::ServiceCallReq {
                service,
                method,
                args,
            } => self.handle_service_call(conn_id, &service, &method, args),
            WireMessage::Ping(nonce) => WireMessage::Pong(nonce),
            other => WireMessage::ServiceCallResp {
                ok: false,
                value: None,
                error: Some(format!("unexpected client wire message: {:?}", other.tag())),
            },
        };
        let out_tag = resp.tag();
        let out_payload = encode_message_payload(&resp)?;
        Ok((out_tag, out_payload))
    }

    fn handle_client_hello(
        &mut self,
        conn_id: u64,
        app_name: &str,
        component: Option<String>,
        device: &DeviceProfile,
        viewport_w: f32,
        viewport_h: f32,
    ) -> BsResult<WireMessage> {
        let resolved_name = if !app_name.is_empty() && self.app_hashes.contains_key(app_name) {
            app_name.to_string()
        } else if let Some(def) = &self.default_app {
            def.clone()
        } else {
            return Err(BsError::new(
                "PLAT-NET-003",
                format!("unknown application '{app_name}'"),
            ));
        };
        let unit_hash = self.app_hashes.get(&resolved_name).cloned().ok_or_else(|| {
            BsError::new("PLAT-NET-003", format!("missing hash for '{resolved_name}'"))
        })?;
        let raw_len = self.raw_units.get(&unit_hash).map(Vec::len).unwrap_or(0);
        let unit = self.store.require(&unit_hash)?;

        self.stats.connections += 1;
        self.conn_apps.insert(conn_id, unit_hash.clone());
        self.sessions.remove(&conn_id);

        let prof = AppRenderProfile::from_unit(&unit, component.as_deref(), raw_len, &unit_hash);
        let decision = select_render_strategy(&prof, device, &unit_hash);
        *self
            .stats
            .strategy_counts
            .entry(decision.strategy.as_str().to_string())
            .or_default() += 1;

        let cache_hit = device.cached_unit_hashes.contains(&unit_hash);
        let needs_unit_fetch = matches!(
            decision.strategy,
            RenderStrategy::ClientReactive | RenderStrategy::SplitZeroHydration
        ) && !cache_hit;
        if cache_hit || matches!(decision.strategy, RenderStrategy::StaticSnapshot | RenderStrategy::ServerDeltaStream) {
            self.stats.bytes_saved_by_cache += raw_len as u64;
        }

        let remote_services_set = collect_unit_services(&unit);
        let remote_services: Vec<String> = remote_services_set.iter().cloned().collect();
        let comp_name = prof.component_name.clone();

        let service_host = self.ensure_service_host(&unit_hash, &unit)?;
        let local_proxy = make_local_service_proxy(Rc::clone(&service_host));

        match decision.strategy {
            RenderStrategy::ClientReactive => Ok(WireMessage::ServerNegotiate {
                strategy: RenderStrategy::ClientReactive,
                unit_hash,
                bsc_size: raw_len,
                needs_unit_fetch,
                remote_services,
                component_name: comp_name,
                initial_scene: Scene::default(),
                initial_snapshot: None,
            }),
            RenderStrategy::StaticSnapshot => {
                let cap_id = self.alloc_cap_id();
                let mut spec = CapsuleSpec::new(&resolved_name, &unit_hash)
                    .with_caps(self.server_caps.iter().cloned())
                    .with_viewport(viewport_w, viewport_h);
                spec.component_name = comp_name.clone();
                spec.working_dir = self.working_dir.clone();
                let cap = Capsule::spawn_with_proxy(
                    cap_id,
                    spec,
                    &self.store,
                    None,
                    remote_services_set,
                    Some(local_proxy),
                )?;
                let initial_scene = cap
                    .live
                    .as_ref()
                    .map(|l| l.scene.clone())
                    .unwrap_or_default();
                Ok(WireMessage::ServerNegotiate {
                    strategy: RenderStrategy::StaticSnapshot,
                    unit_hash,
                    bsc_size: raw_len,
                    needs_unit_fetch: false,
                    remote_services,
                    component_name: comp_name,
                    initial_scene,
                    initial_snapshot: None,
                })
            }
            RenderStrategy::SplitZeroHydration => {
                let cap_id = self.alloc_cap_id();
                let mut spec = CapsuleSpec::new(&resolved_name, &unit_hash)
                    .with_caps(self.server_caps.iter().cloned())
                    .with_viewport(viewport_w, viewport_h);
                spec.component_name = comp_name.clone();
                spec.working_dir = self.working_dir.clone();
                let cap = Capsule::spawn_with_proxy(
                    cap_id,
                    spec,
                    &self.store,
                    None,
                    remote_services_set,
                    Some(local_proxy),
                )?;
                let initial_scene = cap
                    .live
                    .as_ref()
                    .map(|l| l.scene.clone())
                    .unwrap_or_default();
                let snapshot = capture_snapshot(
                    cap.runtime.as_ref(),
                    cap.live.as_ref(),
                    cap.headless_value.as_ref(),
                );
                Ok(WireMessage::ServerNegotiate {
                    strategy: RenderStrategy::SplitZeroHydration,
                    unit_hash,
                    bsc_size: raw_len,
                    needs_unit_fetch,
                    remote_services,
                    component_name: comp_name,
                    initial_scene,
                    initial_snapshot: Some(snapshot),
                })
            }
            RenderStrategy::ServerDeltaStream => {
                let cap_id = self.alloc_cap_id();
                let mut spec = CapsuleSpec::new(&resolved_name, &unit_hash)
                    .with_caps(self.server_caps.iter().cloned())
                    .with_viewport(viewport_w, viewport_h);
                spec.component_name = comp_name.clone();
                spec.working_dir = self.working_dir.clone();
                let cap = Capsule::spawn_with_proxy(
                    cap_id,
                    spec,
                    &self.store,
                    None,
                    remote_services_set,
                    Some(local_proxy),
                )?;
                let initial_scene = cap
                    .live
                    .as_ref()
                    .map(|l| l.scene.clone())
                    .unwrap_or_default();
                self.sessions.insert(
                    conn_id,
                    ServerDeltaSession {
                        unit_hash: unit_hash.clone(),
                        capsule: cap,
                    },
                );
                Ok(WireMessage::ServerNegotiate {
                    strategy: RenderStrategy::ServerDeltaStream,
                    unit_hash,
                    bsc_size: raw_len,
                    needs_unit_fetch: false,
                    remote_services,
                    component_name: comp_name,
                    initial_scene,
                    initial_snapshot: None,
                })
            }
        }
    }

    fn handle_input_event(
        &mut self,
        conn_id: u64,
        path: &[usize],
        hook: &str,
        payload: Option<bs_ir::value::Value>,
    ) -> WireMessage {
        let Some(sess) = self.sessions.get_mut(&conn_id) else {
            return WireMessage::RenderDeltaResp {
                ok: false,
                handled: false,
                revision: 0,
                patches: Vec::new(),
                error: Some("no active ServerDeltaStream session for connection".to_string()),
            };
        };
        let _ = &sess.unit_hash;
        match sess.capsule.dispatch_event(path, hook, payload) {
            Ok((handled, patches, _touched)) => {
                self.stats.delta_events += 1;
                let rev = sess
                    .capsule
                    .live
                    .as_ref()
                    .map(|l| l.scene.revision)
                    .unwrap_or(0);
                WireMessage::RenderDeltaResp {
                    ok: true,
                    handled,
                    revision: rev,
                    patches,
                    error: None,
                }
            }
            Err(e) => WireMessage::RenderDeltaResp {
                ok: false,
                handled: false,
                revision: 0,
                patches: Vec::new(),
                error: Some(e.message),
            },
        }
    }

    fn handle_service_call(
        &mut self,
        conn_id: u64,
        service: &str,
        method: &str,
        args: Vec<bs_ir::value::Value>,
    ) -> WireMessage {
        let Some(unit_hash) = self.conn_apps.get(&conn_id).cloned() else {
            return WireMessage::ServiceCallResp {
                ok: false,
                value: None,
                error: Some("connection has not negotiated an app yet".to_string()),
            };
        };
        let Ok(unit) = self.store.require(&unit_hash) else {
            return WireMessage::ServiceCallResp {
                ok: false,
                value: None,
                error: Some(format!("unit '{unit_hash}' not available")),
            };
        };
        let host = match self.ensure_service_host(&unit_hash, &unit) {
            Ok(h) => h,
            Err(e) => {
                return WireMessage::ServiceCallResp {
                    ok: false,
                    value: None,
                    error: Some(e.message),
                };
            }
        };
        self.stats.service_calls += 1;
        let res = host
            .borrow_mut()
            .call_service_method(service, method, args, Span::new(1, 1));
        match res {
            Ok(val) => {
                if val.contains_secret() {
                    return WireMessage::ServiceCallResp {
                        ok: false,
                        value: None,
                        error: Some(
                            "F-501: service return value contains non-declassified Secret<T>"
                                .to_string(),
                        ),
                    };
                }
                WireMessage::ServiceCallResp {
                    ok: true,
                    value: Some(val),
                    error: None,
                }
            }
            Err(e) => WireMessage::ServiceCallResp {
                ok: false,
                value: None,
                error: Some(e.message),
            },
        }
    }

    fn alloc_cap_id(&mut self) -> u64 {
        let id = self.next_capsule_id;
        self.next_capsule_id += 1;
        id
    }

    fn ensure_service_host(
        &mut self,
        unit_hash: &str,
        unit: &Arc<ExecutableUnit>,
    ) -> BsResult<Rc<RefCell<Runtime>>> {
        if let Some(existing) = self.service_hosts.get(unit_hash) {
            return Ok(Rc::clone(existing));
        }
        let mut rt = Runtime::new(self.working_dir.clone());
        rt.set_sandbox_caps(self.server_caps.iter().cloned().collect());
        rt.capture_output = Some(String::new());
        eval_unit(&mut rt, Arc::clone(unit), false)?;
        let rc = Rc::new(RefCell::new(rt));
        self.service_hosts
            .insert(unit_hash.to_string(), Rc::clone(&rc));
        Ok(rc)
    }
}

fn collect_unit_services(unit: &ExecutableUnit) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = unit
        .bundle
        .partition
        .services
        .iter()
        .map(|s| s.name.clone())
        .collect();
    for decl in &unit.bundle.decls {
        if let CompiledDecl::Service { name, .. } = decl {
            out.insert(name.clone());
        }
    }
    out
}

fn make_local_service_proxy(service_host: Rc<RefCell<Runtime>>) -> ServiceProxyFn {
    Rc::new(RefCell::new(move |service: &str, method: &str, args: Vec<Value>| {
        service_host
            .borrow_mut()
            .call_service_method(service, method, args, Span::new(1, 1))
    }))
}
