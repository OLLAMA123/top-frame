//! On-demand, read-only network diagnostics and guarded process controls.
//! Calls target one host selected by the caller; no port or host scanning.

use std::{
    net::{IpAddr, SocketAddr, UdpSocket},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct Connection {
    pub pid: u32,
    pub process: String,
    pub protocol: String,
    pub local: String,
    pub remote: String,
    pub state: Option<String>,
}

#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct DnsLatency {
    pub key: String,
    pub resolver: String,
    pub server: String,
    pub median_ms: Option<f64>,
    pub samples: u8,
}

#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct TlsExpiry {
    pub host: String,
    pub port: u16,
    pub expires_unix: i64,
    pub days_remaining: i64,
}

/// Read current TCP/UDP sockets with `lsof`; deliberately invoked only on demand.
pub fn connections(pid: Option<u32>) -> Result<Vec<Connection>, String> {
    let text = crate::tools::run_timeout("/usr/sbin/lsof", &["-nP", "-i", "-FpcPn"], 5).ok_or("lsof timed out or is unavailable")?;
    Ok(parse_connections(&text, pid))
}

pub fn parse_connections(text: &str, pid_filter: Option<u32>) -> Vec<Connection> {
    if text.lines().next().is_some_and(|l| l.starts_with('p')) {
        return parse_field_connections(text, pid_filter);
    }
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 10 {
                return None;
            }
            if !matches!(f[4], "IPv4" | "IPv6") {
                return None;
            }
            let (pid, proto, name) = (f[1].parse::<u32>().ok()?, f[7], f[8..].join(" "));
            if pid_filter.is_some_and(|p| p != pid) {
                return None;
            }
            let protocol = match proto {
                "TCP" | "UDP" => proto.to_string(),
                _ => return None,
            };
            let (ends, state) =
                name.split_once(" (").map_or((name.as_str(), None), |(e, s)| (e, Some(s.trim_end_matches(')').to_string())));
            let (local, remote) = ends.split_once("->").map_or((ends, ""), |(l, r)| (l, r));
            Some(Connection { pid, process: f[0].to_string(), protocol, local: local.to_string(), remote: remote.to_string(), state })
        })
        .collect()
}

fn parse_field_connections(text: &str, pid_filter: Option<u32>) -> Vec<Connection> {
    let (mut pid, mut process, mut protocol) = (None, String::new(), None::<String>);
    let mut out = Vec::new();
    for row in text.lines() {
        let Some((field, value)) = row.split_at_checked(1) else { continue };
        match field {
            "p" => {
                pid = value.parse::<u32>().ok();
                process.clear();
                protocol = None;
            }
            "c" => process = value.to_string(),
            "P" => protocol = matches!(value, "TCP" | "UDP").then(|| value.to_string()),
            "n" => {
                let (Some(pid), Some(protocol)) = (pid, protocol.clone()) else { continue };
                if pid_filter.is_some_and(|wanted| wanted != pid) {
                    continue;
                }
                let (ends, state) = value.split_once(" (").map_or((value, None), |(e, s)| (e, Some(s.trim_end_matches(')').to_string())));
                let (local, remote) = ends.split_once("->").map_or((ends, ""), |(l, r)| (l, r));
                out.push(Connection { pid, process: process.clone(), protocol, local: local.into(), remote: remote.into(), state });
            }
            _ => {}
        }
    }
    out
}

fn valid_dns_name(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && !label.starts_with('-')
                && !label.ends_with('-')
        })
}

fn dns_query(host: &str, resolver: IpAddr) -> Option<f64> {
    static NEXT_ID: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(1);
    let id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut q = vec![id.to_be_bytes()[0], id.to_be_bytes()[1], 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in host.split('.') {
        q.push(label.len() as u8);
        q.extend_from_slice(label.as_bytes());
    }
    q.extend_from_slice(&[0, 0, 1, 0, 1]);
    let bind: SocketAddr = if resolver.is_ipv4() { "0.0.0.0:0".parse().ok()? } else { "[::]:0".parse().ok()? };
    let socket = UdpSocket::bind(bind).ok()?;
    socket.set_read_timeout(Some(Duration::from_millis(1200))).ok()?;
    let addr = SocketAddr::new(resolver, 53);
    let start = Instant::now();
    socket.send_to(&q, addr).ok()?;
    let mut response = [0u8; 2048];
    let (n, _) = socket.recv_from(&mut response).ok()?;
    (n >= 12 && response[..2] == q[..2] && response[3] & 0x0f == 0).then(|| start.elapsed().as_secs_f64() * 1000.0)
}

/// Fixed public resolvers in the ranking. Keys are `dns::PRESETS` names, so "Use fastest" can
/// apply the row as-is (a test checks this).
const PUBLIC: &[(&str, &str, &str)] = &[
    ("cloudflare", "Cloudflare", "1.1.1.1"),
    ("google", "Google", "8.8.8.8"),
    ("quad9", "Quad9", "9.9.9.9"),
    ("adguard", "AdGuard", "94.140.14.14"),
    // Only answers for a NextDNS profile that lists this address.
    ("nextdns", "NextDNS (needs your profile)", "45.90.28.0"),
];

/// Resolvers to rank: the public list first, then up to three real system resolvers. A system
/// address already listed keeps its preset key; the loopback stub is never ranked.
fn resolver_targets(system: &[IpAddr]) -> Vec<(String, String, IpAddr)> {
    let mut out: Vec<(String, String, IpAddr)> =
        PUBLIC.iter().filter_map(|(key, label, ip)| Some((key.to_string(), label.to_string(), ip.parse().ok()?))).collect();
    for ip in system
        .iter()
        .filter(|ip| !ip.is_loopback() && !PUBLIC.iter().any(|(_, _, public)| public.parse::<IpAddr>().is_ok_and(|public| public == **ip)))
        .take(3)
    {
        if !out.iter().any(|(_, _, listed)| listed == ip) {
            out.push(("default".into(), "System".into(), *ip));
        }
    }
    out
}

/// Median of the successful samples: the middle one, or the mean of the middle two.
pub fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    Some(if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 })
}

/// Median DNS response times for the system resolvers and fixed public options. Each resolver
/// gets its own thread and three queries; a query has a 1.2 s timeout, so the whole run takes
/// about 3.6 s at most.
pub fn benchmark_dns(host: &str) -> Result<Vec<DnsLatency>, String> {
    if !valid_dns_name(host) {
        return Err("enter one valid DNS hostname".into());
    }
    let system: Vec<IpAddr> = crate::ping::system_resolvers().into_iter().map(|(ip, _)| ip).collect();
    let targets = resolver_targets(&system);
    if targets.is_empty() {
        return Err("no DNS resolvers are configured".into());
    }
    let mut results: Vec<DnsLatency> = std::thread::scope(|s| {
        let handles: Vec<_> = targets
            .into_iter()
            .map(|(key, label, ip)| {
                s.spawn(move || {
                    let ms: Vec<f64> = (0..3).filter_map(|_| dns_query(host, ip)).collect();
                    DnsLatency { key, resolver: label, server: ip.to_string(), samples: ms.len() as u8, median_ms: median(ms) }
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    sort_dns_results(&mut results);
    Ok(results)
}

fn sort_dns_results(results: &mut [DnsLatency]) {
    results.sort_by(|a, b| match (a.median_ms, b.median_ms) {
        (Some(x), Some(y)) => x.total_cmp(&y),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.resolver.cmp(&b.resolver).then_with(|| a.server.cmp(&b.server)),
    });
}

/// Check expiry for exactly one host:port using the system OpenSSL client, bounded to 8 seconds.
pub fn tls_expiry(host: &str, port: u16) -> Result<TlsExpiry, String> {
    if !valid_dns_name(host) || port == 0 {
        return Err("invalid TLS target".into());
    }
    let out = crate::tools::run_timeout(
        "/usr/bin/openssl",
        &["s_client", "-connect", &format!("{host}:{port}"), "-servername", host, "-showcerts", "-quiet"],
        8,
    )
    .ok_or("TLS probe timed out or OpenSSL is unavailable")?;
    let cert = out
        .find("-----BEGIN CERTIFICATE-----")
        .and_then(|i| out[i..].find("-----END CERTIFICATE-----").map(|j| &out[i..i + j + 25]))
        .ok_or("server did not provide a certificate")?;
    let mut child = Command::new("/usr/bin/openssl")
        .args(["x509", "-noout", "-enddate"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    use std::io::Write;
    child.stdin.take().ok_or("could not read certificate")?.write_all(cert.as_bytes()).map_err(|e| e.to_string())?;
    let parsed = child.wait_with_output().map_err(|e| e.to_string())?;
    if !parsed.status.success() {
        return Err("could not parse server certificate expiry".into());
    }
    let line = String::from_utf8_lossy(&parsed.stdout);
    let raw = line.trim().strip_prefix("notAfter=").ok_or("certificate expiry missing")?;
    let expires_unix = chrono::NaiveDateTime::parse_from_str(raw, "%b %e %H:%M:%S %Y GMT")
        .map_err(|_| "unrecognized certificate expiry")?
        .and_utc()
        .timestamp();
    Ok(TlsExpiry {
        host: host.to_string(),
        port,
        expires_unix,
        days_remaining: (expires_unix - chrono::Utc::now().timestamp()).div_euclid(86_400),
    })
}

/// Healthiest responding configured ping target, with lower latency preferred, then less loss.
pub fn best_target(view: &crate::ping::View) -> Option<&crate::ping::Summary> {
    view.targets.iter().filter(|t| t.last.is_some()).min_by(|a, b| a.avg.total_cmp(&b.avg).then_with(|| a.loss.total_cmp(&b.loss)))
}

fn safe_control_target(pid: u32) -> Result<(), String> {
    if pid < 500 || pid == std::process::id() {
        return Err("protected process".into());
    }
    let mut sys = sysinfo::System::new().map_err(|e| e.to_string())?;
    let process = sysinfo::Pid::from_u32(pid);
    sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::Some(&[process]), true, sysinfo::ProcessRefreshKind::nothing());
    let p = sys.process(process).ok_or("process not found")?;
    let uid = crate::platform::proc::current_uid();
    let owner = crate::platform::proc::process_owner(pid).or_else(|| p.user_id().and_then(|o| o.to_string().parse().ok()));
    if owner != Some(uid) {
        return Err("process is not owned by this user".into());
    }
    Ok(())
}

/// Sends only TERM, KILL, STOP or CONT to an existing same-user non-system process.
pub fn signal_process(pid: u32, signal: i32) -> Result<(), String> {
    if ![crate::platform::proc::SIGTERM, crate::platform::proc::SIGKILL, crate::platform::proc::SIGSTOP, crate::platform::proc::SIGCONT]
        .contains(&signal)
    {
        return Err("unsupported process signal".into());
    }
    safe_control_target(pid)?;
    if crate::platform::proc::kill(pid as i32, signal) != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(())
}

/// Safe priority adjustment: same-user non-system process, nice only moves downward in priority.
pub fn renice(pid: u32, nice: i32) -> Result<(), String> {
    if !(0..=20).contains(&nice) {
        return Err("nice value must be 0 through 20".into());
    }
    safe_control_target(pid)?;
    if crate::platform::proc::set_priority(pid, nice) != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(())
}

pub fn connections_for_app(pid: u32) -> Result<Vec<Connection>, String> {
    connections(Some(pid))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_one_host_and_parses_lsof() {
        assert!(valid_dns_name("example.com"));
        assert!(!valid_dns_name("example.com;scan"));
        let sample = "COMMAND PID USER FD TYPE DEVICE SIZE/OFF NODE NAME\nSafari 123 jonas 20u IPv4 0x0 0t0 TCP 10.0.0.2:51000->93.184.216.34:443 (ESTABLISHED)\n";
        let rows = parse_connections(sample, Some(123));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].remote, "93.184.216.34:443");
        assert!(parse_connections(sample, Some(456)).is_empty());
        let fields = "p123\ncGoogle Chrome Helper\nPTCP\nn10.0.0.2:5->93.184.216.34:443 (ESTABLISHED)\n";
        let row = parse_connections(fields, Some(123));
        assert_eq!(row[0].process, "Google Chrome Helper");
        assert_eq!(row[0].protocol, "TCP");
    }
    #[test]
    fn best_target_ignores_unreachable_and_uses_loss_tiebreak() {
        let mk = |host: &str, avg, loss, last| crate::ping::Summary { host: host.into(), avg, loss, last, ..Default::default() };
        let view = crate::ping::View {
            targets: vec![mk("down", 1.0, 0.0, None), mk("loss", 5.0, 5.0, Some(5.0)), mk("best", 5.0, 1.0, Some(5.0))],
            ..Default::default()
        };
        assert_eq!(best_target(&view).unwrap().host, "best");
    }
    #[cfg(unix)]
    #[test]
    fn controls_a_throwaway_same_user_child() {
        let mut child = Command::new("/bin/sleep").arg("10").spawn().unwrap();
        let found = (|| {
            signal_process(child.id(), crate::platform::proc::SIGSTOP)?;
            signal_process(child.id(), crate::platform::proc::SIGCONT)?;
            renice(child.id(), 20)?;
            signal_process(child.id(), crate::platform::proc::SIGTERM)
        })();
        if found.is_err() {
            let _ = child.kill();
        }
        let result = child.wait().unwrap();
        found.unwrap();
        assert_eq!(crate::platform::proc::exit_signal(&result), Some(crate::platform::proc::SIGTERM));
    }

    #[test]
    fn signal_and_nice_are_bounded() {
        assert!(signal_process(22, crate::platform::proc::SIGTERM).is_err());
        assert!(signal_process(600, 999).is_err());
        assert!(renice(600, -1).is_err());
    }

    #[test]
    fn median_is_a_real_median_of_the_successful_samples() {
        assert_eq!(median(vec![]), None);
        assert_eq!(median(vec![7.0]), Some(7.0));
        assert_eq!(median(vec![10.0, 2.0]), Some(6.0), "two samples: the mean of the middle two");
        assert_eq!(median(vec![9.0, 1.0, 3.0]), Some(3.0));
    }

    #[test]
    fn benchmark_targets_use_preset_keys_dedupe_and_skip_the_stub() {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        // The router hands out Cloudflare and the stub is listed: no duplicate row, no loopback row.
        let system = [ip("127.0.0.1"), ip("1.1.1.1"), ip("192.168.1.1"), ip("10.0.0.1"), ip("10.0.0.2")];
        let targets = resolver_targets(&system);
        let keys: Vec<&str> = targets.iter().map(|t| t.0.as_str()).collect();
        assert_eq!(keys, ["cloudflare", "google", "quad9", "adguard", "nextdns", "default", "default", "default"]);
        assert_eq!(targets.iter().filter(|t| t.2 == ip("1.1.1.1")).count(), 1);
        assert!(targets.iter().all(|t| !t.2.is_loopback()));
        // At most three system resolvers are ranked, however many the VPN pushes.
        let many: Vec<IpAddr> = (1..=6).map(|i| ip(&format!("10.0.0.{i}"))).collect();
        assert_eq!(resolver_targets(&many).iter().filter(|t| t.0 == "default").count(), 3);
        // Every public key is a real preset that contains the address we probe.
        for (key, _, addr) in PUBLIC {
            let preset = crate::dns::PRESETS.iter().find(|(n, _)| n == key).expect("preset exists");
            assert!(preset.1.contains(addr), "{key} must set {addr}");
        }
    }

    #[test]
    fn benchmark_targets_do_not_count_public_resolvers_toward_the_system_limit() {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        let system = [ip("1.1.1.1"), ip("8.8.8.8"), ip("10.0.0.1"), ip("10.0.0.2"), ip("10.0.0.3")];
        let targets = resolver_targets(&system);
        let defaults: Vec<IpAddr> = targets.iter().filter(|t| t.0 == "default").map(|t| t.2).collect();
        assert_eq!(defaults, [ip("10.0.0.1"), ip("10.0.0.2"), ip("10.0.0.3")]);
    }

    #[test]
    fn dns_ranking_preserves_keys_and_puts_failed_resolvers_last() {
        let mut rows = vec![
            DnsLatency { key: "default".into(), resolver: "System".into(), server: "1.1.1.1".into(), median_ms: None, samples: 0 },
            DnsLatency {
                key: "cloudflare".into(),
                resolver: "Cloudflare".into(),
                server: "1.1.1.1".into(),
                median_ms: Some(5.0),
                samples: 3,
            },
            DnsLatency { key: "google".into(), resolver: "Google".into(), server: "8.8.8.8".into(), median_ms: Some(15.0), samples: 3 },
        ];
        sort_dns_results(&mut rows);
        assert_eq!(rows.iter().map(|r| r.key.as_str()).collect::<Vec<_>>(), ["cloudflare", "google", "default"]);
    }
}
