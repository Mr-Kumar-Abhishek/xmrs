//! Stratum JSON-RPC 2.0 codec and blocking TCP client with pool failover.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::algorithm::AlgorithmId;
use crate::config::PoolConfig;
use crate::job::{encode_hex, Job, JobResult};
use crate::json::JsonValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerMessage {
    LoginResult {
        req_id: u64,
        client_id: String,
        job: Option<Job>,
    },
    JobNotification(Job),
    SubmitAccepted {
        req_id: u64,
        status: String,
    },
    Error {
        req_id: Option<u64>,
        code: i64,
        message: String,
    },
}

pub fn build_login(req_id: u64, user: &str, pass: &str, rig_id: Option<&str>, agent: &str) -> String {
    let mut params = BTreeMap::new();
    params.insert("login".to_string(), JsonValue::String(user.to_string()));
    params.insert("pass".to_string(), JsonValue::String(pass.to_string()));
    params.insert("agent".to_string(), JsonValue::String(agent.to_string()));
    if let Some(rid) = rig_id {
        params.insert("rigid".to_string(), JsonValue::String(rid.to_string()));
    }
    let mut root = BTreeMap::new();
    root.insert("id".to_string(), JsonValue::Number(req_id as f64));
    root.insert("jsonrpc".to_string(), JsonValue::String("2.0".to_string()));
    root.insert("method".to_string(), JsonValue::String("login".to_string()));
    root.insert("params".to_string(), JsonValue::Object(params));
    format!("{}\n", JsonValue::Object(root).to_json_string())
}

pub fn build_submit(req_id: u64, res: &JobResult) -> String {
    let mut params = BTreeMap::new();
    params.insert("id".to_string(), JsonValue::String(res.client_id.clone()));
    params.insert("job_id".to_string(), JsonValue::String(res.job_id.clone()));
    params.insert(
        "nonce".to_string(),
        JsonValue::String(encode_hex(&res.nonce.to_le_bytes())),
    );
    params.insert(
        "result".to_string(),
        JsonValue::String(encode_hex(&res.result)),
    );
    let mut root = BTreeMap::new();
    root.insert("id".to_string(), JsonValue::Number(req_id as f64));
    root.insert("jsonrpc".to_string(), JsonValue::String("2.0".to_string()));
    root.insert("method".to_string(), JsonValue::String("submit".to_string()));
    root.insert("params".to_string(), JsonValue::Object(params));
    format!("{}\n", JsonValue::Object(root).to_json_string())
}

pub fn build_keepalive(req_id: u64, client_id: &str) -> String {
    let mut params = BTreeMap::new();
    params.insert("id".to_string(), JsonValue::String(client_id.to_string()));
    let mut root = BTreeMap::new();
    root.insert("id".to_string(), JsonValue::Number(req_id as f64));
    root.insert("jsonrpc".to_string(), JsonValue::String("2.0".to_string()));
    root.insert(
        "method".to_string(),
        JsonValue::String("keepalived".to_string()),
    );
    root.insert("params".to_string(), JsonValue::Object(params));
    format!("{}\n", JsonValue::Object(root).to_json_string())
}

fn parse_job_object(obj: &JsonValue, default_algo: AlgorithmId, client_id: &str) -> Result<Job, String> {
    let job_id = obj
        .get("job_id")
        .and_then(|v| v.as_str())
        .ok_or("missing job_id")?;
    let algo = obj
        .get("algo")
        .and_then(|v| v.as_str())
        .map(AlgorithmId::parse)
        .filter(|a| a.is_valid())
        .unwrap_or(default_algo);
    let mut job = Job::new(job_id, algo);
    job.client_id = client_id.to_string();

    if let Some(blob) = obj.get("blob").and_then(|v| v.as_str()) {
        job.set_blob_hex(blob)?;
    }
    if let Some(target) = obj.get("target").and_then(|v| v.as_str()) {
        job.set_target_hex(target)?;
    }
    if let Some(seed) = obj.get("seed_hash").and_then(|v| v.as_str()) {
        job.set_seed_hex(seed)?;
    }
    if let Some(h) = obj.get("height").and_then(|v| v.as_u64()) {
        job.height = h;
    }
    Ok(job)
}

pub fn parse_server_message(
    line: &str,
    default_algo: AlgorithmId,
    current_client_id: &str,
) -> Result<ServerMessage, String> {
    let val = JsonValue::parse(line.trim())?;
    let req_id = val.get("id").and_then(|v| v.as_u64());

    if let Some(err) = val.get("error") {
        if !matches!(err, JsonValue::Null) {
            let code = err.get("code").and_then(|v| v.as_i64()).unwrap_or(-1);
            let msg = err
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown stratum error")
                .to_string();
            return Ok(ServerMessage::Error {
                req_id,
                code,
                message: msg,
            });
        }
    }

    if val.get("method").and_then(|v| v.as_str()) == Some("job") {
        let params = val.get("params").ok_or("job missing params")?;
        let job = parse_job_object(params, default_algo, current_client_id)?;
        return Ok(ServerMessage::JobNotification(job));
    }

    if let Some(res) = val.get("result") {
        let rid = req_id.unwrap_or(0);
        if let Some(cid) = res.get("id").and_then(|v| v.as_str()) {
            let job = match res.get("job") {
                Some(j) if !matches!(j, JsonValue::Null) => {
                    Some(parse_job_object(j, default_algo, cid)?)
                }
                _ => None,
            };
            return Ok(ServerMessage::LoginResult {
                req_id: rid,
                client_id: cid.to_string(),
                job,
            });
        }
        let status = res
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("OK")
            .to_string();
        return Ok(ServerMessage::SubmitAccepted { req_id: rid, status });
    }

    Err("unrecognized stratum message".to_string())
}

pub struct StratumClient {
    stream: TcpStream,
    reader: BufReader<TcpStream>,
    pub client_id: String,
    pub next_id: u64,
    pub default_algo: AlgorithmId,
    pub keepalive_enabled: bool,
}

impl StratumClient {
    pub fn connect_failover(
        pools: &[PoolConfig],
        default_algo: AlgorithmId,
    ) -> Result<(Self, Option<Job>), String> {
        let mut last_err = String::from("no enabled pools configured");
        for pool in pools.iter().filter(|p| p.enabled) {
            if pool.tls {
                last_err = format!(
                    "pool {} requires TLS (stratum+ssl); TLS transport is not enabled on plaintext TcpStream",
                    pool.url
                );
                continue;
            }
            match TcpStream::connect(&pool.url) {
                Ok(stream) => {
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
                    let reader = BufReader::new(
                        stream
                            .try_clone()
                            .map_err(|e| format!("tcp clone failed: {}", e))?,
                    );
                    let mut client = Self {
                        stream,
                        reader,
                        client_id: String::new(),
                        next_id: 1,
                        default_algo: pool.algo.unwrap_or(default_algo),
                        keepalive_enabled: pool.keepalive,
                    };
                    let initial_job = client.login(&pool.user, &pool.pass, pool.rig_id.as_deref())?;
                    return Ok((client, initial_job));
                }
                Err(e) => {
                    last_err = format!("failed connecting to {}: {}", pool.url, e);
                }
            }
        }
        Err(last_err)
    }

    pub fn send_keepalive(&mut self) -> Result<(), String> {
        let id = self.next_id;
        self.next_id += 1;
        let payload = build_keepalive(id, &self.client_id);
        self.stream
            .write_all(payload.as_bytes())
            .map_err(|e| format!("stratum keepalive write failed: {}", e))?;
        self.stream
            .flush()
            .map_err(|e| format!("stratum keepalive flush failed: {}", e))?;
        Ok(())
    }

    pub fn login(&mut self, user: &str, pass: &str, rig_id: Option<&str>) -> Result<Option<Job>, String> {
        let id = self.next_id;
        self.next_id += 1;
        let payload = build_login(id, user, pass, rig_id, concat!("xmrs/", env!("CARGO_PKG_VERSION")));
        self.stream
            .write_all(payload.as_bytes())
            .map_err(|e| format!("stratum write failed: {}", e))?;
        self.stream
            .flush()
            .map_err(|e| format!("stratum flush failed: {}", e))?;

        let msg = self.read_message()?;
        match msg {
            ServerMessage::LoginResult { client_id, job, .. } => {
                self.client_id = client_id;
                Ok(job)
            }
            ServerMessage::Error { message, .. } => Err(format!("login rejected: {}", message)),
            other => Err(format!("unexpected login response: {:?}", other)),
        }
    }

    pub fn submit(&mut self, res: &JobResult) -> Result<String, String> {
        let id = self.next_id;
        self.next_id += 1;
        let payload = build_submit(id, res);
        self.stream
            .write_all(payload.as_bytes())
            .map_err(|e| format!("stratum submit write failed: {}", e))?;
        self.stream
            .flush()
            .map_err(|e| format!("stratum submit flush failed: {}", e))?;

        match self.read_message()? {
            ServerMessage::SubmitAccepted { status, .. } => Ok(status),
            ServerMessage::Error { message, .. } => Err(format!("share rejected: {}", message)),
            other => Err(format!("unexpected submit response: {:?}", other)),
        }
    }

    pub fn read_message(&mut self) -> Result<ServerMessage, String> {
        let mut line = String::new();
        let n = self
            .reader
            .read_line(&mut line)
            .map_err(|e| format!("stratum read failed: {}", e))?;
        if n == 0 {
            return Err("stratum connection closed".to_string());
        }
        parse_server_message(&line, self.default_algo, &self.client_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codec_builds_and_parses_stratum_messages() {
        let login = build_login(1, "wallet", "x", Some("rig1"), "xmrs/0.1.0");
        assert!(login.contains("\"method\":\"login\""));
        assert!(login.contains("\"rigid\":\"rig1\""));

        let resp = r#"{"id":1,"jsonrpc":"2.0","error":null,"result":{"id":"sess42","job":{"job_id":"j1","blob":"07070707070707070707070707070707070707070707070707070707070707070707070707070700000000070707070707070707070707070707070707070707070707070707070707070707","target":"ffffff00","algo":"cn-pico"}}}"#;
        match parse_server_message(resp, AlgorithmId::Rx0, "").unwrap() {
            ServerMessage::LoginResult {
                req_id,
                client_id,
                job: Some(j),
            } => {
                assert_eq!(req_id, 1);
                assert_eq!(client_id, "sess42");
                assert_eq!(j.id, "j1");
                assert_eq!(j.algo, AlgorithmId::CnPico0);
            }
            other => panic!("unexpected: {:?}", other),
        }
    }
}
