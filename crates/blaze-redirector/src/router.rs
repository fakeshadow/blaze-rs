//! Stateless per-listener Blaze Redirector route resolution.

use std::collections::HashMap;

use blaze_proto::heat2::truncate_utf8_bytes;
use blaze_proto::redirector_http::ParsedServerInstanceRequest;
use blaze_proto::v3_15::redirector::ERR_REDIRECTOR_NO_MATCHING_INSTANCE;
use blaze_runtime::redirector::{RedirectorContext, RedirectorTarget, RedirectorTargetProvider};

use crate::config::ValidatedRoute;

#[derive(Debug, Clone)]
struct CompiledRoute {
    target: RedirectorTarget,
    environments_lower: Vec<String>,
    platforms_lower: Vec<String>,
    default_dns_addr: u32,
    include_empty_lists: Option<bool>,
    ca_certificates_der: Vec<Vec<u8>>,
}

/// Stateless route lookup table attached to a single Redirector listener.
#[derive(Debug, Clone)]
pub struct ListenerRouteTable {
    listener_name: String,
    by_service_lower: HashMap<String, Vec<CompiledRoute>>,
}

impl ListenerRouteTable {
    /// Build a route lookup table for `listener_name` from validated routes.
    #[must_use]
    pub fn from_routes(listener_name: impl Into<String>, routes: Vec<ValidatedRoute>) -> Self {
        let mut by_service_lower: HashMap<String, Vec<CompiledRoute>> = HashMap::new();
        for route in routes {
            let compiled = CompiledRoute {
                target: RedirectorTarget {
                    hostname: route.hostname,
                    ip: route.ip,
                    port: route.port,
                    secure: route.secure,
                },
                environments_lower: route.environments_lower,
                platforms_lower: route.platforms_lower,
                default_dns_addr: route.default_dns_addr,
                include_empty_lists: route.include_empty_lists,
                ca_certificates_der: route.ca_certificates_der,
            };
            for svc in route.service_names_lower {
                by_service_lower
                    .entry(svc)
                    .or_default()
                    .push(compiled.clone());
            }
        }
        Self {
            listener_name: listener_name.into(),
            by_service_lower,
        }
    }

    fn resolve_route(&self, parsed: &ParsedServerInstanceRequest<'_>) -> Option<&CompiledRoute> {
        let svc = parsed.service_name.as_deref()?.trim();
        if svc.is_empty() {
            return None;
        }
        let candidates = lookup_service_ci(&self.by_service_lower, svc)?;
        let req_env = parsed
            .environment
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let req_plat = parsed
            .platform
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let mut best: Option<(u8, &CompiledRoute)> = None;
        for candidate in candidates {
            let Some(env_score) = match_score(&candidate.environments_lower, req_env) else {
                continue;
            };
            let Some(plat_score) = match_score(&candidate.platforms_lower, req_plat) else {
                continue;
            };
            let total = (env_score << 1) | plat_score;
            if best.is_none_or(|(best_score, _)| total > best_score) {
                best = Some((total, candidate));
            }
        }
        best.map(|(_, route)| route)
    }
}

fn lookup_service_ci<'a>(
    by_service_lower: &'a HashMap<String, Vec<CompiledRoute>>,
    svc: &str,
) -> Option<&'a Vec<CompiledRoute>> {
    if !svc.bytes().any(|b| b.is_ascii_uppercase()) {
        return by_service_lower.get(svc);
    }
    let bytes = svc.as_bytes();
    if bytes.len() <= 128 {
        let mut buf = [0u8; 128];
        buf[..bytes.len()].copy_from_slice(bytes);
        buf[..bytes.len()].make_ascii_lowercase();
        if let Ok(lower) = std::str::from_utf8(&buf[..bytes.len()]) {
            return by_service_lower.get(lower);
        }
    }
    by_service_lower.get(&svc.to_ascii_lowercase())
}

fn match_score(allowed_lower: &[String], actual: Option<&str>) -> Option<u8> {
    if allowed_lower.is_empty() {
        return Some(0);
    }
    let actual = actual?;
    if allowed_lower
        .iter()
        .any(|entry| entry.eq_ignore_ascii_case(actual))
    {
        Some(1)
    } else {
        None
    }
}

impl RedirectorTargetProvider for ListenerRouteTable {
    fn target(&self, request: &ParsedServerInstanceRequest<'_>) -> RedirectorTarget {
        self.resolve_route(request)
            .map(|r| r.target.clone())
            .unwrap_or_else(|| RedirectorTarget {
                hostname: String::new(),
                ip: std::net::Ipv4Addr::LOCALHOST,
                port: 0,
                secure: false,
            })
    }

    fn try_target_with_context(
        &self,
        ctx: &RedirectorContext<'_>,
    ) -> Result<RedirectorTarget, u16> {
        self.resolve_route(ctx.parsed)
            .map(|r| r.target.clone())
            .ok_or(ERR_REDIRECTOR_NO_MATCHING_INSTANCE)
    }

    fn ca_certificates_with_context(&self, ctx: &RedirectorContext<'_>) -> Vec<Vec<u8>> {
        self.resolve_route(ctx.parsed)
            .map(|r| r.ca_certificates_der.clone())
            .unwrap_or_default()
    }

    fn error_messages_for_context(
        &self,
        ctx: &RedirectorContext<'_>,
        _err_code: u16,
    ) -> Vec<String> {
        let svc = ctx
            .parsed
            .service_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        match svc {
            Some(name) => {
                let safe_name = truncate_utf8_bytes(name, 64);
                vec![format!(
                    "no matching server instance for service '{safe_name}' on listener '{}'",
                    self.listener_name
                )]
            }
            None => vec![format!(
                "missing service name on listener '{}'",
                self.listener_name
            )],
        }
    }

    fn include_empty_lists_for_context(&self, ctx: &RedirectorContext<'_>, default: bool) -> bool {
        self.resolve_route(ctx.parsed)
            .and_then(|r| r.include_empty_lists)
            .unwrap_or(default)
    }

    fn default_dns_address_for_context(&self, ctx: &RedirectorContext<'_>) -> u32 {
        self.resolve_route(ctx.parsed)
            .map_or(0, |r| r.default_dns_addr)
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::net::{Ipv4Addr, SocketAddr};

    use super::*;

    fn mk_route(
        name: &str,
        services: &[&str],
        envs: &[&str],
        plats: &[&str],
        port: u16,
    ) -> ValidatedRoute {
        ValidatedRoute {
            name: name.to_owned(),
            service_names_lower: services.iter().map(|s| s.to_ascii_lowercase()).collect(),
            environments_lower: envs.iter().map(|s| s.to_ascii_lowercase()).collect(),
            platforms_lower: plats.iter().map(|s| s.to_ascii_lowercase()).collect(),
            listeners: Vec::new(),
            hostname: format!("{name}.example.invalid"),
            ip: Ipv4Addr::new(192, 0, 2, (port & 0xff) as u8),
            port,
            secure: false,
            default_dns_addr: 0,
            include_empty_lists: None,
            ca_certificates_der: Vec::new(),
        }
    }

    fn mk_req<'a>(
        svc: Option<&'a str>,
        env: Option<&'a str>,
        plat: Option<&'a str>,
    ) -> ParsedServerInstanceRequest<'a> {
        ParsedServerInstanceRequest {
            service_name: svc.map(Cow::Borrowed),
            environment: env.map(Cow::Borrowed),
            platform: plat.map(Cow::Borrowed),
            ..Default::default()
        }
    }

    #[test]
    fn resolves_sibling_routes_fallback_and_specificity_regardless_of_order() {
        let table = ListenerRouteTable::from_routes(
            "blaze3",
            vec![
                mk_route(
                    "specific-stest-ps3",
                    &["gamma-ps3"],
                    &["stest"],
                    &["ps3"],
                    10001,
                ),
                mk_route("env-stest", &["gamma-ps3"], &["stest"], &[], 10002),
                mk_route("plat-ps4", &["gamma-ps3"], &[], &["ps4"], 10003),
                mk_route("fallback", &["gamma-ps3"], &[], &[], 10004),
            ],
        );
        let peer: SocketAddr = "127.0.0.1:40000".parse().unwrap();

        let resolve = |svc: Option<&str>, env: Option<&str>, plat: Option<&str>| {
            let parsed = mk_req(svc, env, plat);
            let ctx = RedirectorContext {
                peer,
                parsed: &parsed,
                first_party_id: None,
            };
            table.try_target_with_context(&ctx)
        };

        // Highest specificity (env + plat) wins.
        assert_eq!(
            resolve(Some("GAMMA-PS3"), Some("STEST"), Some("PS3"))
                .unwrap()
                .port,
            10001
        );
        // Env-only beats plat-only and fallback when plat mismatches first candidate.
        assert_eq!(
            resolve(Some("gamma-ps3"), Some("stest"), Some("ps4"))
                .unwrap()
                .port,
            10002
        );
        // Plat-only matches when earlier env-restricted candidates fail.
        assert_eq!(
            resolve(Some("gamma-ps3"), Some("prod"), Some("ps4"))
                .unwrap()
                .port,
            10003
        );
        // Wildcard fallback matches when earlier env/plat candidates fail.
        assert_eq!(
            resolve(Some("gamma-ps3"), Some("prod"), Some("ps3"))
                .unwrap()
                .port,
            10004
        );
        assert_eq!(resolve(Some("gamma-ps3"), None, None).unwrap().port, 10004);

        // Unknown service or missing service returns ERR_REDIRECTOR_NO_MATCHING_INSTANCE.
        assert_eq!(
            resolve(Some("unknown"), Some("prod"), None),
            Err(ERR_REDIRECTOR_NO_MATCHING_INSTANCE)
        );
        assert_eq!(
            resolve(None, Some("prod"), None),
            Err(ERR_REDIRECTOR_NO_MATCHING_INSTANCE)
        );
    }

    #[test]
    fn truncates_oversized_service_name_in_error_messages() {
        let table = ListenerRouteTable::from_routes("blaze3", Vec::new());
        let huge_name = "a".repeat(10_000);
        let parsed = mk_req(Some(&huge_name), None, None);
        let ctx = RedirectorContext {
            peer: "127.0.0.1:40000".parse().unwrap(),
            parsed: &parsed,
            first_party_id: None,
        };
        let msgs = table.error_messages_for_context(&ctx, ERR_REDIRECTOR_NO_MATCHING_INSTANCE);
        assert_eq!(msgs.len(), 1);
        assert!(
            msgs[0].len() < 160,
            "error message too long: {}",
            msgs[0].len()
        );
    }
}
