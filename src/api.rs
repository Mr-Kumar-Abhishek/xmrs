//! Loopback HTTP/1.1 summary, backends & config API (/1/summary, /2/summary, /1/backends, /2/backends, /1/config).

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::algorithm::AlgorithmId;
use crate::arch::CpuProfile;
use crate::crypto::aes::has_hw_aes;
use crate::gpu::{GpuDevice, GpuModel};
use crate::gpu_runtime::GpuRuntimeStatus;
use crate::json::JsonValue;

#[derive(Clone)]
pub struct ApiMetrics {
    pub worker_id: String,
    pub algo: AlgorithmId,
    pub threads: usize,
    pub huge_pages: bool,
    pub restricted: bool,
    pub gpu_statuses: Vec<GpuRuntimeStatus>,
    pub config_summary_json: String,
    pub accepted: Arc<AtomicU64>,
    pub rejected: Arc<AtomicU64>,
    pub total_hashes: Arc<AtomicU64>,
    pub started_at: Instant,
}

impl ApiMetrics {
    pub fn to_summary_json(&self) -> String {
        let uptime = self.started_at.elapsed().as_secs();
        let hashes = self.total_hashes.load(Ordering::Relaxed);
        let elapsed = self.started_at.elapsed().as_secs_f64().max(1e-9);
        let hps = (hashes as f64) / elapsed;

        let mut results = BTreeMap::new();
        results.insert(
            "shares_good".to_string(),
            JsonValue::Number(self.accepted.load(Ordering::Relaxed) as f64),
        );
        results.insert(
            "shares_total".to_string(),
            JsonValue::Number(
                (self.accepted.load(Ordering::Relaxed) + self.rejected.load(Ordering::Relaxed))
                    as f64,
            ),
        );
        results.insert("hashes_total".to_string(), JsonValue::Number(hashes as f64));

        let mut hashrate = BTreeMap::new();
        hashrate.insert(
            "total".to_string(),
            JsonValue::Array(vec![
                JsonValue::Number((hps * 100.0).round() / 100.0),
                JsonValue::Null,
                JsonValue::Null,
            ]),
        );

        let profile = CpuProfile::detect();
        let features_json = profile
            .features
            .summary_list()
            .into_iter()
            .map(|f| JsonValue::String(f.to_string()))
            .collect();

        let mut root = BTreeMap::new();
        root.insert(
            "version".to_string(),
            JsonValue::String(env!("CARGO_PKG_VERSION").to_string()),
        );
        root.insert("kind".to_string(), JsonValue::String("xmrs".to_string()));
        root.insert(
            "arch".to_string(),
            JsonValue::String(profile.arch.name().to_string()),
        );
        root.insert(
            "isa_class".to_string(),
            JsonValue::String(profile.isa_class.as_str().to_string()),
        );
        root.insert(
            "bit_width".to_string(),
            JsonValue::Number(profile.bit_width.bits() as f64),
        );
        root.insert(
            "endianness".to_string(),
            JsonValue::String(profile.endianness.as_str().to_string()),
        );
        root.insert("cpu_brand".to_string(), JsonValue::String(profile.brand));
        root.insert("hw_aes".to_string(), JsonValue::Bool(has_hw_aes()));
        root.insert("huge_pages".to_string(), JsonValue::Bool(self.huge_pages));
        root.insert("cpu_features".to_string(), JsonValue::Array(features_json));
        root.insert(
            "gpu_devices_detected".to_string(),
            JsonValue::Number(GpuDevice::detect_all().len() as f64),
        );
        root.insert(
            "gpu_profiles_supported".to_string(),
            JsonValue::Number(GpuModel::all_supported().len() as f64),
        );
        root.insert(
            "hopper_max_run_secs".to_string(),
            JsonValue::Number(crate::gpu::HOPPER_MAX_RUN_SECS as f64),
        );
        root.insert(
            "hopper_strict_max_run_secs".to_string(),
            JsonValue::Number(crate::gpu::HOPPER_STRICT_MAX_RUN_SECS as f64),
        );
        root.insert(
            "worker_id".to_string(),
            JsonValue::String(self.worker_id.clone()),
        );
        root.insert(
            "algo".to_string(),
            JsonValue::String(self.algo.name().to_string()),
        );
        root.insert(
            "threads".to_string(),
            JsonValue::Number(self.threads as f64),
        );
        root.insert("uptime".to_string(), JsonValue::Number(uptime as f64));
        root.insert("results".to_string(), JsonValue::Object(results));
        root.insert("hashrate".to_string(), JsonValue::Object(hashrate));
        JsonValue::Object(root).to_json_string()
    }

    pub fn to_backends_json(&self) -> String {
        let profile = CpuProfile::detect();
        let mut cpu_obj = BTreeMap::new();
        cpu_obj.insert("type".to_string(), JsonValue::String("cpu".to_string()));
        cpu_obj.insert("enabled".to_string(), JsonValue::Bool(true));
        cpu_obj.insert("threads".to_string(), JsonValue::Number(self.threads as f64));
        cpu_obj.insert("hw_aes".to_string(), JsonValue::Bool(has_hw_aes()));
        cpu_obj.insert("huge_pages".to_string(), JsonValue::Bool(self.huge_pages));
        cpu_obj.insert(
            "features".to_string(),
            JsonValue::Array(
                profile
                    .features
                    .summary_list()
                    .into_iter()
                    .map(|s| JsonValue::String(s.to_string()))
                    .collect(),
            ),
        );

        let mut backends = vec![JsonValue::Object(cpu_obj)];
        for st in &self.gpu_statuses {
            let mut gobj = BTreeMap::new();
            match st {
                GpuRuntimeStatus::Disabled => {
                    gobj.insert("type".to_string(), JsonValue::String("gpu".to_string()));
                    gobj.insert("enabled".to_string(), JsonValue::Bool(false));
                    gobj.insert("status".to_string(), JsonValue::String("disabled".to_string()));
                }
                GpuRuntimeStatus::Active {
                    backend,
                    devices,
                    kernel_compiled,
                } => {
                    gobj.insert(
                        "type".to_string(),
                        JsonValue::String(backend.as_str().to_string()),
                    );
                    gobj.insert("enabled".to_string(), JsonValue::Bool(true));
                    gobj.insert("status".to_string(), JsonValue::String("active".to_string()));
                    gobj.insert("kernel_compiled".to_string(), JsonValue::Bool(*kernel_compiled));
                    gobj.insert(
                        "devices".to_string(),
                        JsonValue::Array(
                            devices
                                .iter()
                                .map(|d| JsonValue::String(d.clone()))
                                .collect(),
                        ),
                    );
                }
                GpuRuntimeStatus::DriverUnavailable { backend, reason } => {
                    gobj.insert(
                        "type".to_string(),
                        JsonValue::String(backend.as_str().to_string()),
                    );
                    gobj.insert("enabled".to_string(), JsonValue::Bool(false));
                    gobj.insert(
                        "status".to_string(),
                        JsonValue::String("driver_unavailable".to_string()),
                    );
                    gobj.insert("reason".to_string(), JsonValue::String(reason.clone()));
                }
            }
            backends.push(JsonValue::Object(gobj));
        }

        JsonValue::Array(backends).to_json_string()
    }
}

pub struct ApiServer {
    pub addr: SocketAddr,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl ApiServer {
    pub fn start(
        host: &str,
        port: u16,
        access_token: Option<String>,
        metrics: ApiMetrics,
    ) -> Result<Self, String> {
        let listener = TcpListener::bind((host, port))
            .map_err(|e| format!("failed binding HTTP API on {}:{}: {}", host, port, e))?;
        let addr = listener
            .local_addr()
            .map_err(|e| format!("local_addr failed: {}", e))?;
        let _ = listener.set_nonblocking(true);

        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop);

        let handle = thread::spawn(move || {
            while !stop_flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        handle_conn(stream, access_token.as_deref(), &metrics);
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(25));
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(Self {
            addr,
            stop,
            handle: Some(handle),
        })
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn handle_conn(mut stream: TcpStream, token: Option<&str>, metrics: &ApiMetrics) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
        return;
    }
    let path = req_line.split_whitespace().nth(1).unwrap_or("/");

    let mut auth_header: Option<String> = None;
    loop {
        let mut hdr = String::new();
        if reader.read_line(&mut hdr).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = hdr.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.trim().eq_ignore_ascii_case("authorization") {
                auth_header = Some(v.trim().to_string());
            }
        }
    }

    if let Some(expected) = token {
        let ok = auth_header
            .as_deref()
            .and_then(|h| h.strip_prefix("Bearer "))
            .map(|t| t.trim() == expected)
            .unwrap_or(false);
        if !ok {
            write_http(&mut stream, "401 Unauthorized", r#"{"error":"Unauthorized"}"#);
            return;
        }
    }

    match path {
        "/2/summary" | "/1/summary" => {
            let body = metrics.to_summary_json();
            write_http(&mut stream, "200 OK", &body);
        }
        "/2/backends" | "/1/backends" => {
            let body = metrics.to_backends_json();
            write_http(&mut stream, "200 OK", &body);
        }
        "/1/config" => {
            if metrics.restricted && token.is_none() {
                write_http(&mut stream, "403 Forbidden", r#"{"error":"Forbidden"}"#);
            } else {
                write_http(&mut stream, "200 OK", &metrics.config_summary_json);
            }
        }
        _ => {
            write_http(&mut stream, "404 Not Found", r#"{"error":"Not Found"}"#);
        }
    }
}

fn write_http(stream: &mut TcpStream, status: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        body.len(),
        body
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}
