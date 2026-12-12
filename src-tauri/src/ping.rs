//! PingBar part: ICMP latency + loss per host, DNS resolver latency, captive portal and
//! public IP checks. Everything runs as light async tasks; no extra threads.

use crate::settings::Settings;
use serde::Serialize;
use std::{
    collections::VecDeque,
    net::{IpAddr, SocketAddr, SocketAddrV6},
    sync::{Arc, Mutex, MutexGuard, OnceLock},
    time::{Duration, Instant},
};
use surge_ping::{Client, Config, PingIdentifier, PingSequence, ICMP};
use tauri::async_runtime::{spawn, JoinHandle};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{lookup_host, TcpStream, UdpSocket},
    time::{sleep, timeout},
};

const PAYLOAD: [u8; 32] = [0x42; 32];
/// Samples sent to the UI sparkline.
const SPARK: usize = 60;

/// A web target (`https://...`), not a host named like `httpbin.org`.
fn is_web(spec: &str) -> bool {
    spec.starts_with("http://") || spec.starts_with("https://")
}

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct Target {
    pub host: String,
    /// `None` = lost probe. Capped at the configured loss window.
    pub window: VecDeque<Option<f32>>,
    times: VecDeque<u64>,
    /// Results of the extra probe bursts (`true` = answered) when loss is measured actively.
    pub burst: VecDeque<bool>,
    /// ICMP is blocked (some VPNs, ProtonVPN) and the probes fell back to TCP port 443.
    pub via_tcp: bool,
    cap: usize,
}

fn push_capped<T>(q: &mut VecDeque<T>, cap: usize, v: T) {
    if q.len() == cap {
        q.pop_front();
    }
    q.push_back(v);
}

impl Target {
    fn new(host: String, cap: usize) -> Self {
        Self {
            host,
            window: VecDeque::with_capacity(cap),
            times: VecDeque::with_capacity(cap),
            burst: VecDeque::new(),
            via_tcp: false,
            cap,
        }
    }
    fn push(&mut self, v: Option<f32>) {
        push_capped(&mut self.window, self.cap, v);
        push_capped(&mut self.times, self.cap, crate::history::unix_now_ms());
    }
    fn push_burst(&mut self, ok: bool) {
        push_capped(&mut self.burst, self.cap, ok);
    }
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct DnsResult {
    pub server: String,
    pub ms: Option<f32>,
    pub system: bool,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Captive {
    /// `unknown` | `ok` | `portal` | `offline`
    pub state: String,
    pub url: Option<String>,
}

#[derive(Default)]
pub struct Shared {
    pub targets: Vec<Target>,
    /// Loss comes from probe bursts instead of the regular probe stream.
    pub loss_active: bool,
    pub dns: Vec<DnsResult>,
    pub captive: Captive,
    pub public_ip: Option<String>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub host: String,
    pub last: Option<f32>,
    pub min: f32,
    pub avg: f32,
    pub max: f32,
    pub jitter: f32,
    /// Percent of probes in the window that got no reply.
    pub loss: f32,
    pub samples: usize,
    pub hist: Vec<Option<f32>>,
    pub hist_times: Vec<u64>,
    /// Measured over TCP port 443 because ICMP gets no answer.
    pub via_tcp: bool,
}

#[derive(Serialize, Clone, Default)]
pub struct View {
    pub targets: Vec<Summary>,
    pub dns: Vec<DnsResult>,
    pub captive: Captive,
    pub public_ip: Option<String>,
}

pub fn summarize(host: &str, window: &VecDeque<Option<f32>>) -> Summary {
    let ok: Vec<f32> = window.iter().flatten().copied().collect();
    let n = window.len();
    let mut s = Summary {
        host: host.to_string(),
        last: window.back().copied().flatten(),
        samples: n,
        hist: window.iter().rev().take(SPARK).rev().copied().collect(),
        ..Summary::default()
    };
    if n > 0 {
        s.loss = 100.0 * (n - ok.len()) as f32 / n as f32;
    }
    if !ok.is_empty() {
        s.min = ok.iter().copied().fold(f32::MAX, f32::min);
        s.max = ok.iter().copied().fold(0.0, f32::max);
        s.avg = ok.iter().sum::<f32>() / ok.len() as f32;
        if ok.len() > 1 {
            // Adjacent successful samples only; a lost probe breaks the sequence.
            let deltas: Vec<f32> =
                window.iter().zip(window.iter().skip(1)).filter_map(|(a, b)| Some((b.as_ref()? - a.as_ref()?).abs())).collect();
            if !deltas.is_empty() {
                s.jitter = deltas.iter().sum::<f32>() / deltas.len() as f32;
            }
        }
    }
    s
}

/// Like `summarize`, but the loss comes from the burst window when there is one.
pub fn summarize_with(host: &str, window: &VecDeque<Option<f32>>, burst: Option<&VecDeque<bool>>) -> Summary {
    let mut s = summarize(host, window);
    if let Some(b) = burst.filter(|b| !b.is_empty()) {
        s.loss = 100.0 * b.iter().filter(|ok| !**ok).count() as f32 / b.len() as f32;
    }
    s
}

impl Shared {
    pub fn view(&self) -> View {
        View {
            targets: self
                .targets
                .iter()
                .map(|t| Summary {
                    via_tcp: t.via_tcp,
                    hist_times: t.times.iter().rev().take(SPARK).rev().copied().collect(),
                    ..summarize_with(&t.host, &t.window, self.loss_active.then_some(&t.burst))
                })
                .collect(),
            dns: self.dns.clone(),
            captive: self.captive.clone(),
            public_ip: self.public_ip.clone(),
        }
    }
}

// ---------------------------------------------------------------- probes (ICMP and TCP)

fn client_for(addr: IpAddr) -> Option<&'static Client> {
    static V4: OnceLock<Option<Client>> = OnceLock::new();
    static V6: OnceLock<Option<Client>> = OnceLock::new();
    let (cell, kind) = if addr.is_ipv4() { (&V4, ICMP::V4) } else { (&V6, ICMP::V6) };
    cell.get_or_init(|| Client::new(&Config::builder().kind(kind).build()).ok()).as_ref()
}

async fn make_pinger(host: &str, ident: u16) -> Option<surge_ping::Pinger> {
    let addr = timeout(Duration::from_secs(3), lookup_host((host, 0))).await.ok()?.ok()?.next()?.ip();
    let mut p = client_for(addr)?.pinger(addr, PingIdentifier(ident)).await;
    p.timeout(Duration::from_millis(1500));
    Some(p)
}

/// Port an ICMP target falls back to when ICMP is blocked.
const FALLBACK_PORT: u16 = 443;
/// ICMP failures in a row before the TCP fallback is tried.
const FALLBACK_AFTER: u32 = 3;
/// While on the fallback, ICMP is tried again every this many probes.
const ICMP_RETRY_EVERY: u32 = 30;

/// Milliseconds to open a TCP connection, `None` when it does not open within 1.5 s.
async fn tcp_rtt(host: &str, port: u16) -> Option<f32> {
    let t0 = Instant::now();
    let stream = timeout(Duration::from_millis(1500), TcpStream::connect((host, port))).await.ok()?.ok()?;
    drop(stream);
    Some(t0.elapsed().as_secs_f32() * 1000.0)
}

/// One reachability probe: an ICMP echo, or the time to open a TCP connection for
/// `tcp:host:port` targets. An ICMP target whose echoes go unanswered while TCP port 443 opens
/// (VPNs and networks that block ICMP) is measured over TCP instead of showing as offline.
enum Prober {
    Icmp { host: String, ident: u16, pinger: Option<surge_ping::Pinger>, seq: u16, fails: u32, tcp: bool, since: u32, port: u16 },
    Tcp { host: String, port: u16 },
    Http { url: String },
}

/// `curl -w '%{http_code} %{time_starttransfer}'`: milliseconds to the first byte of the reply,
/// or `None` when nothing answered or the server failed (5xx).
pub fn parse_http(out: &str) -> Option<f32> {
    let mut it = out.split_whitespace();
    let code: u16 = it.next()?.parse().ok()?;
    let secs: f32 = it.next()?.parse().ok()?;
    ((100..500).contains(&code) && secs.is_finite()).then_some(secs * 1000.0)
}

/// HTTP targets are probed at most every 5 s: each probe is a full connection (and TLS) to
/// somebody else's server.
fn interval_for(spec: &str, every: Duration) -> Duration {
    if is_web(spec) {
        every.max(Duration::from_secs(5))
    } else {
        every
    }
}

impl Prober {
    fn new(spec: &str, ident: u16) -> Self {
        if spec.starts_with("http://") || spec.starts_with("https://") {
            return Prober::Http { url: spec.to_string() };
        }
        match spec.strip_prefix("tcp:").and_then(|r| r.rsplit_once(':')) {
            // `tcp:[2606:4700::1111]:443`: the brackets are URL syntax, not part of the address.
            Some((h, p)) => {
                Prober::Tcp { host: h.trim_start_matches('[').trim_end_matches(']').to_string(), port: p.parse().unwrap_or(443) }
            }
            None => {
                Prober::Icmp { host: spec.to_string(), ident, pinger: None, seq: 0, fails: 0, tcp: false, since: 0, port: FALLBACK_PORT }
            }
        }
    }

    /// The probes run over TCP because ICMP is blocked.
    fn via_tcp(&self) -> bool {
        matches!(self, Prober::Icmp { tcp: true, .. })
    }

    /// Round-trip time in milliseconds, `None` when nothing came back.
    async fn probe(&mut self) -> Option<f32> {
        match self {
            Prober::Tcp { host, port } => tcp_rtt(host, *port).await,
            Prober::Http { url } => {
                // curl does TLS the way the system does; `-q` ignores any ~/.curlrc, `--proto`
                // refuses anything but HTTP(S), and no shell is involved.
                let out = timeout(
                    Duration::from_secs(7),
                    tokio::process::Command::new(if cfg!(target_os = "macos") { "/usr/bin/curl" } else { "curl" })
                        .args([
                            "-q",
                            "-s",
                            "-I",
                            "-o",
                            if cfg!(windows) { "NUL" } else { "/dev/null" },
                            "--proto",
                            "=http,https",
                            "--max-time",
                            "6",
                            "-A",
                            "TopFrame",
                        ])
                        .args(["-w", "%{http_code} %{time_starttransfer}", "--", url.as_str()])
                        .stdin(std::process::Stdio::null())
                        .stderr(std::process::Stdio::null())
                        .kill_on_drop(true)
                        .output(),
                )
                .await
                .ok()?
                .ok()?;
                parse_http(&String::from_utf8_lossy(&out.stdout))
            }
            Prober::Icmp { host, ident, pinger, seq, fails, tcp, since, port } => {
                // On the fallback, stay on TCP and only now and then see whether ICMP is back.
                let mut tcp_failed = false;
                if *tcp {
                    *since += 1;
                    if *since % ICMP_RETRY_EVERY != 0 {
                        if let Some(r) = tcp_rtt(host, *port).await {
                            return Some(r);
                        }
                        tcp_failed = true;
                    }
                }
                if pinger.is_none() {
                    *pinger = make_pinger(host, *ident).await;
                }
                let rtt = match pinger.as_mut() {
                    Some(p) => {
                        *seq = seq.wrapping_add(1);
                        p.ping(PingSequence(*seq), &PAYLOAD).await.ok().map(|(_, d)| d.as_secs_f32() * 1000.0)
                    }
                    None => None,
                };
                if rtt.is_some() {
                    (*fails, *tcp) = (0, false);
                    return rtt;
                }
                *fails += 1;
                // ICMP silent: if TCP 443 answers, the host is up and only ICMP is blocked.
                if *tcp || *fails >= FALLBACK_AFTER {
                    // Not a second 1.5 s connect in one probe: it slowed sampling (and outage
                    // detection) by half while a host on the fallback was down.
                    let r = if tcp_failed { None } else { tcp_rtt(host, *port).await };
                    if r.is_some() && !*tcp {
                        (*tcp, *since) = (true, 0);
                    }
                    *tcp = r.is_some();
                    if r.is_some() {
                        return r;
                    }
                }
                // Re-resolve after a run of failures: covers network changes and VPN switches.
                if *fails >= 5 {
                    *pinger = None;
                    *fails = 0;
                }
                None
            }
        }
    }
}

fn ident(idx: usize) -> u16 {
    (std::process::id() as u16).wrapping_add(idx as u16)
}

async fn ping_loop(shared: Arc<Mutex<Shared>>, idx: usize, spec: String, every: Duration) {
    let every = interval_for(&spec, every);
    let mut prober = Prober::new(&spec, ident(idx));
    loop {
        let t0 = Instant::now();
        let rtt = prober.probe().await;
        if let Some(t) = lock(&shared).targets.get_mut(idx) {
            t.push(rtt);
            t.via_tcp = prober.via_tcp();
        }
        sleep(every.saturating_sub(t0.elapsed())).await;
    }
}

/// PingBar's "active" loss mode: every `every` a quick burst of `n` probes.
async fn burst_loop(shared: Arc<Mutex<Shared>>, idx: usize, spec: String, every: Duration, n: u32) {
    let mut prober = Prober::new(&spec, ident(idx).wrapping_add(100));
    loop {
        sleep(every).await;
        for _ in 0..n {
            let ok = prober.probe().await.is_some();
            if let Some(t) = lock(&shared).targets.get_mut(idx) {
                t.push_burst(ok);
            }
            sleep(Duration::from_millis(150)).await;
        }
    }
}

// ---------------------------------------------------------------- DNS

pub fn dns_query(id: u16, name: &str) -> Vec<u8> {
    let mut q = Vec::with_capacity(32);
    q.extend_from_slice(&id.to_be_bytes());
    q.extend_from_slice(&[0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0]); // RD, QDCOUNT=1
    for label in name.split('.') {
        q.push(label.len().min(63) as u8);
        q.extend_from_slice(&label.as_bytes()[..label.len().min(63)]);
    }
    q.push(0);
    q.extend_from_slice(&[0, 1, 0, 1]); // A, IN
    q
}

/// A response to our query with RCODE NOERROR or NXDOMAIN: the resolver answered.
pub fn dns_reply_ok(id: u16, buf: &[u8]) -> bool {
    buf.len() >= 12 && buf[..2] == id.to_be_bytes() && buf[2] & 0x80 != 0 && matches!(buf[3] & 0x0f, 0 | 3)
}

/// A resolver address and its IPv6 scope id (0 when it has none).
pub type Resolver = (IpAddr, u32);

/// `fe80::1%en0` keeps its zone as a scope id: a link-local server cannot be reached without it.
fn parse_scoped(token: &str) -> Option<Resolver> {
    let (ip, zone) = match token.split_once('%') {
        Some((ip, zone)) => (ip, Some(zone)),
        None => (token, None),
    };
    Some((ip.parse().ok()?, zone.map_or(0, scope_id)))
}

/// Numeric zones are taken as they are, names go through the system (0 when unknown).
#[cfg(unix)]
fn scope_id(zone: &str) -> u32 {
    zone.parse().unwrap_or_else(|_| std::ffi::CString::new(zone).map_or(0, |name| unsafe { libc::if_nametoindex(name.as_ptr()) }))
}

#[cfg(not(unix))]
fn scope_id(zone: &str) -> u32 {
    zone.parse().unwrap_or(0)
}

pub fn parse_resolv(text: &str) -> Vec<Resolver> {
    let mut out: Vec<Resolver> = vec![];
    for line in text.lines() {
        let mut it = line.split_whitespace();
        if it.next() == Some("nameserver") {
            if let Some(r) = it.next().and_then(parse_scoped) {
                if !out.contains(&r) {
                    out.push(r);
                }
            }
        }
    }
    out
}

/// Nameservers of the first default-scope resolver that names a non-loopback server, from
/// `scutil --dns`. The "for scoped queries" section is skipped: it is per interface.
pub fn parse_scutil_dns(text: &str) -> Vec<Resolver> {
    let mut block: Vec<Resolver> = vec![];
    for line in text.lines().map(str::trim) {
        if line.starts_with("DNS configuration (for scoped") {
            break;
        }
        if line.starts_with("resolver #") {
            if !block.is_empty() {
                return block;
            }
            continue;
        }
        // `nameserver[0] : 192.168.1.1`, possibly with a `%en0` scope on IPv6.
        let Some((_, value)) = line.strip_prefix("nameserver[").and_then(|r| r.split_once("] : ")) else { continue };
        if let Some(r) = parse_scoped(value.trim()) {
            if !r.0.is_loopback() && !block.contains(&r) {
                block.push(r);
            }
        }
    }
    block
}

/// The real upstream resolvers. On macOS `/etc/resolv.conf` only names the local stub
/// (127.0.0.1), so `scutil --dns` is asked first.
pub fn system_resolvers() -> Vec<Resolver> {
    if let Some(text) = crate::tools::run_timeout("/usr/sbin/scutil", &["--dns"], 3) {
        let found = parse_scutil_dns(&text);
        if !found.is_empty() {
            return found;
        }
    }
    std::fs::read_to_string("/etc/resolv.conf").map(|t| parse_resolv(&t)).unwrap_or_default()
}

/// The socket address to query. An IPv6 link-local server needs its scope id to route at all.
pub fn resolver_dest((ip, scope): Resolver) -> SocketAddr {
    match ip {
        IpAddr::V6(v6) => SocketAddrV6::new(v6, 53, 0, scope).into(),
        IpAddr::V4(_) => SocketAddr::new(ip, 53),
    }
}

async fn dns_probe(server: Resolver) -> Option<f32> {
    let bind: SocketAddr = if server.0.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" }.parse().ok()?;
    let sock = UdpSocket::bind(bind).await.ok()?;
    sock.connect(resolver_dest(server)).await.ok()?;
    let id = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0)
        ^ std::process::id()) as u16;
    let t0 = Instant::now();
    sock.send(&dns_query(id, "example.com")).await.ok()?;
    let mut buf = [0u8; 512];
    let n = timeout(Duration::from_secs(2), sock.recv(&mut buf)).await.ok()?.ok()?;
    dns_reply_ok(id, &buf[..n]).then(|| t0.elapsed().as_secs_f32() * 1000.0)
}

async fn dns_loop(shared: Arc<Mutex<Shared>>) {
    loop {
        // The loopback stub answers in under 1 ms: never show it as a latency to the resolver.
        let system: Vec<Resolver> = system_resolvers().into_iter().filter(|r| !r.0.is_loopback()).collect();
        let mut servers: Vec<(Resolver, bool)> = system.iter().map(|r| (*r, true)).collect();
        for p in ["1.1.1.1", "8.8.8.8", "9.9.9.9"] {
            let ip: IpAddr = p.parse().expect("static ip");
            if !servers.iter().any(|((s, _), _)| *s == ip) {
                servers.push(((ip, 0), false));
            }
        }
        servers.truncate(6);
        let mut out = vec![];
        for (r, sys) in servers {
            out.push(DnsResult { server: r.0.to_string(), ms: dns_probe(r).await, system: sys });
        }
        lock(&shared).dns = out;
        sleep(Duration::from_secs(20)).await;
    }
}

// ---------------------------------------------------------------- HTTP helpers

async fn http_get(host: &str, path: &str) -> Option<String> {
    let mut s = timeout(Duration::from_secs(5), TcpStream::connect((host, 80))).await.ok()?.ok()?;
    let req = format!("GET {path} HTTP/1.0\r\nHost: {host}\r\nUser-Agent: TopFrame\r\nConnection: close\r\n\r\n");
    s.write_all(req.as_bytes()).await.ok()?;
    let mut buf = Vec::with_capacity(2048);
    timeout(Duration::from_secs(5), s.take(4096).read_to_end(&mut buf)).await.ok()?.ok()?;
    Some(String::from_utf8_lossy(&buf).into_owned())
}

/// Apple's captive-portal probe answers `Success`; anything else on the wire is a portal.
pub fn classify_captive(resp: Option<&str>) -> Captive {
    let Some(r) = resp.filter(|r| r.starts_with("HTTP/")) else {
        return Captive { state: "offline".into(), url: None };
    };
    let (head, body) = r.split_once("\r\n\r\n").unwrap_or((r, ""));
    if head.lines().next().is_some_and(|l| l.contains(" 200")) && body.contains("Success") {
        return Captive { state: "ok".into(), url: None };
    }
    let url = head
        .lines()
        .find_map(|l| l.strip_prefix("Location:").or_else(|| l.strip_prefix("location:")))
        .map(|u| u.trim().to_string())
        .filter(|u| u.starts_with("http://") || u.starts_with("https://"));
    Captive { state: "portal".into(), url }
}

async fn captive_loop(shared: Arc<Mutex<Shared>>) {
    loop {
        let c = classify_captive(http_get("captive.apple.com", "/hotspot-detect.html").await.as_deref());
        lock(&shared).captive = c;
        sleep(Duration::from_secs(60)).await;
    }
}

async fn ip_loop(shared: Arc<Mutex<Shared>>) {
    loop {
        let ip = http_get("api.ipify.org", "/")
            .await
            .and_then(|r| r.split_once("\r\n\r\n").map(|(_, b)| b.trim().to_string()))
            .filter(|b| b.parse::<IpAddr>().is_ok());
        lock(&shared).public_ip = ip;
        sleep(Duration::from_secs(600)).await;
    }
}

/// (Re)starts every task for the given settings. Abort the returned handles to stop them.
pub fn start(shared: &Arc<Mutex<Shared>>, cfg: &Settings) -> Vec<JoinHandle<()>> {
    {
        let mut g = lock(shared);
        g.loss_active = cfg.loss_mode == "active";
        g.targets = cfg.ping_hosts.iter().map(|h| Target::new(h.clone(), cfg.loss_window as usize)).collect();
        g.dns.clear();
        g.captive = Captive { state: "unknown".into(), url: None };
        g.public_ip = None;
    }
    let every = Duration::from_secs(cfg.ping_interval_s as u64);
    let mut tasks: Vec<JoinHandle<()>> =
        cfg.ping_hosts.iter().enumerate().map(|(i, h)| spawn(ping_loop(shared.clone(), i, h.clone(), every))).collect();
    if cfg.loss_mode == "active" {
        let every = Duration::from_secs(cfg.active_interval_s as u64);
        // No bursts at web servers: one HEAD every few seconds is plenty.
        for (i, h) in cfg.ping_hosts.iter().enumerate().filter(|(_, h)| !is_web(h)) {
            tasks.push(spawn(burst_loop(shared.clone(), i, h.clone(), every, cfg.active_burst)));
        }
    }
    if cfg.dns_probe {
        tasks.push(spawn(dns_loop(shared.clone())));
    }
    if cfg.captive_check {
        tasks.push(spawn(captive_loop(shared.clone())));
    }
    if cfg.public_ip {
        tasks.push(spawn(ip_loop(shared.clone())));
    }
    tasks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn win(v: &[Option<f32>]) -> VecDeque<Option<f32>> {
        v.iter().copied().collect()
    }

    #[test]
    fn summary_stats() {
        let s = summarize("h", &win(&[Some(10.0), Some(20.0), None, Some(30.0)]));
        assert_eq!((s.min, s.avg, s.max), (10.0, 20.0, 30.0));
        assert_eq!(s.loss, 25.0);
        assert_eq!(s.jitter, 10.0); // loss breaks adjacency; only 10→20 contributes
        assert_eq!(s.last, Some(30.0));
    }

    #[test]
    fn summary_all_lost_and_empty() {
        assert_eq!(summarize("h", &win(&[None, None])).loss, 100.0);
        assert_eq!(summarize("h", &win(&[])), Summary { host: "h".into(), ..Summary::default() });
    }

    #[test]
    fn burst_window_overrides_loss() {
        let mut t = Target::new("h".into(), 3);
        [Some(1.0), Some(2.0), Some(3.0)].into_iter().for_each(|v| t.push(v));
        assert_eq!(summarize_with("h", &t.window, Some(&t.burst)).loss, 0.0); // no bursts yet: passive
        [true, false, false, true].into_iter().for_each(|ok| t.push_burst(ok));
        assert_eq!(t.burst.len(), 3); // capped
        assert!((summarize_with("h", &t.window, Some(&t.burst)).loss - 66.666_67).abs() < 0.01);
        assert_eq!(summarize_with("h", &t.window, None).loss, 0.0);
    }

    #[tokio::test]
    async fn icmp_target_falls_back_to_tcp_and_says_so() {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((s, _)) = l.accept().await {
                drop(s);
            }
        });
        // A target already on the fallback keeps measuring over TCP.
        let mut p =
            Prober::Icmp { host: "127.0.0.1".into(), ident: 7, pinger: None, seq: 0, fails: FALLBACK_AFTER, tcp: true, since: 0, port };
        assert!(p.probe().await.is_some(), "TCP answers while on the fallback");
        assert!(p.via_tcp());
        // Nothing listens: neither ICMP-less TCP nor the fallback answers, so it is down.
        let mut q = Prober::Icmp { host: "127.0.0.1".into(), ident: 8, pinger: None, seq: 0, fails: 0, tcp: true, since: 0, port: 1 };
        if q.probe().await.is_none() {
            assert!(!q.via_tcp(), "a dead fallback is dropped");
        }
    }

    #[test]
    fn prober_specs() {
        assert!(matches!(Prober::new("tcp:example.com:443", 1), Prober::Tcp { port: 443, .. }));
        assert!(matches!(Prober::new("tcp:[2606:4700::1111]:443", 1), Prober::Tcp { ref host, port: 443 } if host == "2606:4700::1111"));
        assert!(matches!(Prober::new("1.1.1.1", 1), Prober::Icmp { .. }));
        assert!(matches!(Prober::new("https://example.com/", 1), Prober::Http { .. }));
        assert_eq!(parse_http("200 0.042"), Some(42.0));
        assert_eq!(parse_http("405 0.1"), Some(100.0), "a server that refuses HEAD still answered");
        assert_eq!(parse_http("503 0.1"), None);
        assert_eq!(parse_http("000 0.000"), None);
        assert_eq!(parse_http(""), None);
        assert_eq!(interval_for("https://x/", Duration::from_secs(2)), Duration::from_secs(5));
        assert_eq!(interval_for("1.1.1.1", Duration::from_secs(2)), Duration::from_secs(2));
    }

    #[test]
    fn target_window_is_capped() {
        let mut t = Target::new("h".into(), 3);
        (0..5).for_each(|i| t.push(Some(i as f32)));
        assert_eq!(t.window.iter().flatten().copied().collect::<Vec<_>>(), vec![2.0, 3.0, 4.0]);
    }

    #[test]
    fn dns_packet_roundtrip() {
        let q = dns_query(0xBEEF, "example.com");
        assert_eq!(q.len(), 12 + 13 + 4);
        assert_eq!(&q[..2], &[0xBE, 0xEF]);
        let mut reply = q.clone();
        reply[2] |= 0x80; // QR
        assert!(dns_reply_ok(0xBEEF, &reply));
        assert!(!dns_reply_ok(0x1234, &reply));
        reply[3] = 0x02; // SERVFAIL
        assert!(!dns_reply_ok(0xBEEF, &reply));
        reply[3] = 0x03; // NXDOMAIN still proves the resolver answered
        assert!(dns_reply_ok(0xBEEF, &reply));
    }

    #[test]
    fn scutil_dns_picks_the_default_resolvers_upstream() {
        // Resolver #1 is the local stub only, #2 is mDNS (no servers), #3 is the router.
        let t = "DNS configuration\n\nresolver #1\n  search domain[0] : lan\n  nameserver[0] : 127.0.0.1\n  flags    : Request A records\n\n\
resolver #2\n  domain   : local\n  options  : mdns\n  timeout  : 5\n\n\
resolver #3\n  nameserver[0] : 192.168.1.1\n  nameserver[1] : fe80::1%en0\n  nameserver[2] : 192.168.1.1\n  if_index : 15 (en0)\n  reach    : 0x00020002 (Reachable)\n\n\
DNS configuration (for scoped queries)\n\nresolver #1\n  nameserver[0] : 10.8.0.1\n  if_index : 20 (utun3)\n";
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        let found = parse_scutil_dns(t);
        assert_eq!(found.iter().map(|r| r.0).collect::<Vec<_>>(), vec![ip("192.168.1.1"), ip("fe80::1")]);
        assert!(parse_scutil_dns("resolver #1\n  nameserver[0] : ::1\n").is_empty());
    }

    #[test]
    fn resolv_conf_parsing() {
        let t = "# c\nnameserver 192.168.1.1\nnameserver fe80::1%7\nnameserver 192.168.1.1\nsearch lan\n";
        let found = parse_resolv(t);
        assert_eq!(found, vec![(IpAddr::from([192, 168, 1, 1]), 0), ("fe80::1".parse().unwrap(), 7)]);
    }

    #[test]
    fn link_local_resolver_keeps_its_zone_for_the_probe() {
        // The zone survives parsing and reaches the socket address, so the probe can connect.
        let (ip, scope) = parse_scoped("fe80::1%7").unwrap();
        assert_eq!((ip.to_string().as_str(), scope), ("fe80::1", 7));
        let dest = resolver_dest((ip, scope));
        assert_eq!(dest, SocketAddr::V6(SocketAddrV6::new("fe80::1".parse().unwrap(), 53, 0, 7)));
        assert!(matches!(resolver_dest((IpAddr::from([8, 8, 8, 8]), 0)), SocketAddr::V4(a) if a.port() == 53));
        #[cfg(unix)]
        {
            // A named zone resolves to the interface index: the loopback interface always exists.
            let lo = if cfg!(target_os = "macos") { "lo0" } else { "lo" };
            assert!(parse_scoped(&format!("fe80::1%{lo}")).is_some_and(|r| r.1 > 0));
        }
    }

    #[test]
    fn captive_classification() {
        let ok = "HTTP/1.0 200 OK\r\n\r\n<HTML><BODY>Success</BODY></HTML>";
        assert_eq!(classify_captive(Some(ok)).state, "ok");
        let portal = "HTTP/1.1 302 Found\r\nLocation: http://login.example/x\r\n\r\n";
        let c = classify_captive(Some(portal));
        assert_eq!((c.state.as_str(), c.url.as_deref()), ("portal", Some("http://login.example/x")));
        assert_eq!(classify_captive(None).state, "offline");
        assert_eq!(classify_captive(Some("garbage")).state, "offline");
    }
}
