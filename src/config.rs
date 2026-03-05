use crate::log;
use ipnet::IpNet;
use serde::Deserialize;
use std::collections::HashSet;
use std::net::IpAddr;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct RawConfig {
    allowed_cidr_and_port: Vec<RawRule>,
}

#[derive(Deserialize)]
struct RawRule {
    cidr: String,
    ports: Vec<u16>,
}

pub struct Rule {
    pub network: IpNet,
    pub ports: HashSet<u16>,
}

pub struct Config {
    pub rules: Vec<Rule>,
}

impl Config {
    pub fn is_allowed(&self, ip: IpAddr, port: u16) -> bool {
        self.rules
            .iter()
            .any(|rule| rule.network.contains(&ip) && rule.ports.contains(&port))
    }
}

static CONFIG: OnceLock<Option<Config>> = OnceLock::new();

/// 環境変数 CONNECT_GUARD_CONFIG から設定ファイルを読み込みます。
/// 読み込みは初回呼び出し時に1回だけ実行されます。
/// 読み込み失敗時は None を返します（フェイルクローズ）。
pub fn get_config() -> &'static Option<Config> {
    CONFIG.get_or_init(|| {
        let path = match std::env::var("CONNECT_GUARD_CONFIG") {
            Ok(p) => p,
            Err(_) => {
                log::log_error("CONNECT_GUARD_CONFIG is not set, denying all TCP connections");
                return None;
            }
        };

        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                log::log_error_with("failed to read config: ", &e.to_string());
                return None;
            }
        };

        let raw: RawConfig = match serde_yaml_ng::from_str(&content) {
            Ok(r) => r,
            Err(e) => {
                log::log_error_with("failed to parse YAML: ", &e.to_string());
                return None;
            }
        };

        let rules: Result<Vec<Rule>, _> = raw
            .allowed_cidr_and_port
            .into_iter()
            .map(|r| {
                r.cidr.parse::<IpNet>().map(|network| Rule {
                    network,
                    ports: r.ports.into_iter().collect(),
                })
            })
            .collect();

        match rules {
            Ok(rules) => {
                log::log_rules_loaded(rules.len(), &path);
                Some(Config { rules })
            }
            Err(e) => {
                log::log_error_with("invalid CIDR: ", &e.to_string());
                None
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_config(rules: Vec<(&str, Vec<u16>)>) -> Config {
        Config {
            rules: rules
                .into_iter()
                .map(|(cidr, ports)| Rule {
                    network: cidr.parse().unwrap(),
                    ports: ports.into_iter().collect(),
                })
                .collect(),
        }
    }

    #[test]
    fn test_ipv4_allowed() {
        let config = make_config(vec![("10.0.0.0/8", vec![80, 443])]);
        assert!(config.is_allowed("10.1.2.3".parse().unwrap(), 80));
        assert!(config.is_allowed("10.255.255.255".parse().unwrap(), 443));
    }

    #[test]
    fn test_ipv4_wrong_port() {
        let config = make_config(vec![("10.0.0.0/8", vec![80, 443])]);
        assert!(!config.is_allowed("10.1.2.3".parse().unwrap(), 22));
    }

    #[test]
    fn test_ipv4_wrong_cidr() {
        let config = make_config(vec![("10.0.0.0/8", vec![80, 443])]);
        assert!(!config.is_allowed("192.168.1.1".parse().unwrap(), 80));
    }

    #[test]
    fn test_ipv6_allowed() {
        let config = make_config(vec![("fd00::/8", vec![443])]);
        assert!(config.is_allowed("fd00::1".parse().unwrap(), 443));
    }

    #[test]
    fn test_ipv6_denied() {
        let config = make_config(vec![("fd00::/8", vec![443])]);
        assert!(!config.is_allowed("2001:db8::1".parse().unwrap(), 443));
    }

    #[test]
    fn test_multiple_rules() {
        let config = make_config(vec![
            ("10.0.0.0/8", vec![80, 443]),
            ("192.168.1.0/24", vec![22, 3306]),
        ]);
        assert!(config.is_allowed("10.0.0.1".parse().unwrap(), 80));
        assert!(config.is_allowed("192.168.1.100".parse().unwrap(), 22));
        assert!(!config.is_allowed("192.168.2.1".parse().unwrap(), 22));
    }

    #[test]
    fn test_empty_rules() {
        let config = make_config(vec![]);
        assert!(!config.is_allowed("10.0.0.1".parse().unwrap(), 80));
    }
}
