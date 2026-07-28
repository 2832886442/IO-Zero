use crate::cli::CommonArgs;
use crate::error::{IoZeroError, Result};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigRule {
    pub pattern: String,
    pub path: Option<String>,
    pub dir_name: Option<String>,
    pub force: Option<bool>,
    pub recursive: Option<bool>,
    pub regex: Option<bool>,
    pub glob: Option<bool>,
    pub ignore_case: Option<bool>,
    pub extension: Option<Vec<String>>,
    pub file_type: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(flatten)]
    pub rules: std::collections::HashMap<String, ConfigRule>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let file = File::open(path)
            .map_err(|e| IoZeroError::ConfigError(format!("无法打开配置文件: {}", e)))?;

        let reader = BufReader::new(file);
        let config: Config = serde_json::from_reader(reader)
            .map_err(|e| IoZeroError::ConfigError(format!("配置文件解析失败: {}", e)))?;

        Ok(config)
    }

    pub fn load_toml(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| IoZeroError::ConfigError(format!("读取配置文件失败: {}", e)))?;

        let config: Config = toml::from_str(&content)?;

        Ok(config)
    }

    pub fn get_rule(&self, name: &str) -> Result<&ConfigRule> {
        self.rules
            .get(name)
            .ok_or_else(|| IoZeroError::ConfigError(format!("未找到规则: {}", name)))
    }

    pub fn list_rules(&self) -> Vec<String> {
        self.rules.keys().cloned().collect()
    }
}

pub fn rule_to_common_args(rule: &ConfigRule) -> CommonArgs {
    CommonArgs {
        pattern: Some(rule.pattern.clone()),
        path: rule.path.clone().map(PathBuf::from),
        dir_name: rule.dir_name.clone(),
        force: rule.force.unwrap_or(false),
        dry_run: false,
        recursive: rule.recursive.unwrap_or(false),
        regex: rule.regex.unwrap_or(false),
        glob: rule.glob.unwrap_or(false),
        ignore_case: rule.ignore_case.unwrap_or(false),
        extension: rule.extension.clone(),
        file_type: rule.file_type.clone(),
        config: None,
        yes: false,
        parallel: false,
        log_file: None,
        verbose: false,
    }
}

pub fn find_config_file() -> Option<PathBuf> {
    let candidates = ["./io-zero.toml", "./io-zero.json"];

    for candidate in candidates {
        let path = PathBuf::from(candidate);
        if path.exists() {
            return Some(path);
        }
    }

    None
}
