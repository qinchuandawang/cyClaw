use std::fs;
use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

const CYCLE_DIR: &str = ".cyclaw";
const CONFIG_FILE: &str = "config.yaml";
const LOCK_DIR: &str = "locks";
/// create_new 成功后写入 pid 之间存在极短窗口，宽限期内不把空文件判为陈旧。
const LOCK_WRITE_GRACE: Duration = Duration::from_secs(2);
static LOCK_NONCE_SEQ: AtomicU64 = AtomicU64::new(0);

/// 项目级进程锁，使用独占文件避免 watch、Agent 和插件同时覆盖同一份产物。
#[derive(Debug)]
pub struct ProjectLock {
    path: PathBuf,
    token: String,
}

impl Drop for ProjectLock {
    fn drop(&mut self) {
        // 仅在内容仍与获取时一致时删除，避免误删他人重建的锁。
        if fs::read_to_string(&self.path).is_ok_and(|content| content.trim() == self.token) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

pub fn acquire_lock(project_root: &Path, name: &str, timeout: Duration) -> Result<ProjectLock> {
    let lock_dir = project_root.join(CYCLE_DIR).join(LOCK_DIR);
    fs::create_dir_all(&lock_dir)
        .with_context(|| format!("无法创建锁目录: {}", lock_dir.display()))?;
    let path = lock_dir.join(format!("{}.lock", sanitize_lock_name(name)));
    let deadline = Instant::now() + timeout;

    loop {
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                use std::io::Write;
                let token = new_lock_token();
                writeln!(file, "{}", token)?;
                // 同步落盘，缩小其他线程读到空锁文件的窗口。
                file.sync_all()?;
                return Ok(ProjectLock { path, token });
            }
            Err(error)
                if error.kind() == ErrorKind::AlreadyExists
                    || (error.kind() == ErrorKind::PermissionDenied && path.exists()) =>
            {
                if lock_is_stale(&path) {
                    let _ = fs::remove_file(&path);
                    continue;
                }
                // Windows 可能将已存在锁文件的 create_new 竞争报告为 PermissionDenied。
                if Instant::now() >= deadline {
                    anyhow::bail!("获取项目锁超时: {}", path.display());
                }
                thread::sleep(Duration::from_millis(50));
            }
            Err(error) => {
                return Err(error).with_context(|| format!("无法创建项目锁: {}", path.display()));
            }
        }
    }
}

pub fn lock_exists(project_root: &Path, name: &str) -> bool {
    let path = project_root
        .join(CYCLE_DIR)
        .join(LOCK_DIR)
        .join(format!("{}.lock", sanitize_lock_name(name)));
    path.exists() && !lock_is_stale(&path)
}

/// 生成带随机 nonce 的锁 token：`<pid>:<时间戳>-<进程内序号>`。
fn new_lock_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    let seq = LOCK_NONCE_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{}:{:x}-{:x}", std::process::id(), nanos, seq)
}

fn lock_is_stale(path: &Path) -> bool {
    let Ok(content) = fs::read_to_string(path) else {
        // 读取失败时保守视为存活，避免删除他人持有的锁。
        return false;
    };
    let Some(pid) = content
        .trim()
        .split(':')
        .next()
        .and_then(|value| value.trim().parse::<u32>().ok())
    else {
        // 空文件或损坏文件：可能正处于 create_new 与写入之间。
        return match fs::metadata(path).and_then(|metadata| metadata.modified()) {
            Ok(modified) if modified.elapsed().is_ok_and(|age| age < LOCK_WRITE_GRACE) => false,
            Ok(_) => {
                eprintln!(
                    "cyClaw 锁文件内容损坏且已超过宽限期，判定为陈旧: {}",
                    path.display()
                );
                true
            }
            Err(_) => false,
        };
    };
    if pid == std::process::id() {
        return false;
    }
    // 仅当明确判定进程已退出时锁才算陈旧；Running/Unknown 一律视为存活，
    // 避免因进程查询失败而误删存活锁导致互斥静默失效。
    matches!(process_is_running(pid), ProcessState::NotRunning)
}

enum ProcessState {
    Running,
    NotRunning,
    Unknown,
}

fn process_is_running(pid: u32) -> ProcessState {
    #[cfg(windows)]
    {
        let filter = format!("PID eq {}", pid);
        match std::process::Command::new("tasklist")
            .args(["/FI", &filter, "/NH"])
            .output()
        {
            Ok(output) if output.status.success() => {
                let pid_text = pid.to_string();
                let found = String::from_utf8_lossy(&output.stdout).lines().any(|line| {
                    let mut fields = line.split_whitespace();
                    fields.next().is_some() && fields.next() == Some(pid_text.as_str())
                });
                if found {
                    ProcessState::Running
                } else {
                    ProcessState::NotRunning
                }
            }
            Ok(_) | Err(_) => ProcessState::Unknown,
        }
    }
    #[cfg(unix)]
    {
        match std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .status()
        {
            Ok(status) if status.success() => ProcessState::Running,
            Ok(_) => ProcessState::NotRunning,
            Err(_) => ProcessState::Unknown,
        }
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = pid;
        ProcessState::Unknown
    }
}

fn sanitize_lock_name(name: &str) -> String {
    name.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect()
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum PermissionLevel {
    ReadOnly,
    LocalKnowledgeWrite,
    DocsWrite,
    ModelCall,
    Automation,
    Shell,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyConfig {
    pub schema_version: u32,
    pub permissions: PermissionConfig,
    pub model_policy: ModelPolicy,
    pub automation: AutomationPolicy,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PermissionConfig {
    pub default_level: PermissionLevel,
    pub read_scope: Vec<String>,
    pub write_scopes: Vec<String>,
    pub denied_paths: Vec<String>,
    pub allow_model_call: bool,
    pub allow_network: bool,
    pub allow_docs_apply: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelPolicy {
    pub max_context_chars: usize,
    pub allow_source_snippets: bool,
    pub allow_config_snippets: bool,
    pub redact_secrets: bool,
    pub max_concurrent_calls: usize,
    pub request_timeout_seconds: u64,
    pub max_retries: usize,
    pub min_interval_millis: u64,
    #[serde(default)]
    pub cache_model_responses: bool,
    #[serde(default = "default_model_input_tokens")]
    pub max_input_tokens: usize,
    #[serde(default = "default_model_output_tokens")]
    pub max_output_tokens: usize,
    #[serde(default = "default_daily_model_tokens")]
    pub daily_token_budget: usize,
    /// 任务级重试退避基准（秒）：第 n 次重试延迟 = base * 2^(n-1)。
    #[serde(default = "default_retry_base_delay_seconds")]
    pub retry_base_delay_seconds: i64,
    /// 任务级重试上限（含首次执行），耗尽后降级为人工处理。
    #[serde(default = "default_retry_max_attempts")]
    pub retry_max_attempts: usize,
    /// 任务级退避上限（秒），避免等待时间无限增长。
    #[serde(default = "default_retry_max_backoff_seconds")]
    pub retry_max_backoff_seconds: i64,
    /// 开启候选知识审查的双角色模式：审查者之外增加对抗性怀疑者复核。
    #[serde(default)]
    pub review_critic_enabled: bool,
}

fn default_model_input_tokens() -> usize {
    12000
}
fn default_model_output_tokens() -> usize {
    512
}
fn default_daily_model_tokens() -> usize {
    100000
}
fn default_retry_base_delay_seconds() -> i64 {
    60
}
fn default_retry_max_attempts() -> usize {
    5
}
fn default_retry_max_backoff_seconds() -> i64 {
    3600
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AutomationPolicy {}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyCheck {
    pub allowed: bool,
    pub reason: String,
    pub normalized_path: String,
}

pub fn policy_path(project_root: &Path) -> PathBuf {
    project_root.join(CYCLE_DIR).join(CONFIG_FILE)
}

pub fn load_or_default(project_root: &Path) -> Result<PolicyConfig> {
    let path = policy_path(project_root);
    if !path.exists() {
        return Ok(default_policy());
    }

    let content = fs::read_to_string(&path)
        .with_context(|| format!("无法读取配置文件: {}", path.display()))?;
    let value: serde_yaml::Value = serde_yaml::from_str(&content)?;
    Ok(policy_from_yaml(value))
}

pub fn set_permission(project_root: &Path, key: &str, enabled: bool) -> Result<PolicyConfig> {
    let _lock = acquire_lock(project_root, "policy", Duration::from_secs(5))?;
    let path = policy_path(project_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut value = if path.exists() {
        serde_yaml::from_str::<serde_yaml::Value>(&fs::read_to_string(&path)?)?
    } else {
        serde_yaml::to_value(default_policy())?
    };
    let mapping = value
        .as_mapping_mut()
        .with_context(|| "cyClaw 配置不是 YAML 对象")?;
    let permissions_key = serde_yaml::Value::String("permissions".to_string());
    let permissions = mapping
        .entry(permissions_key)
        .or_insert_with(|| serde_yaml::Value::Mapping(Default::default()))
        .as_mapping_mut()
        .with_context(|| "permissions 不是 YAML 对象")?;
    let allowed = ["allow_model_call", "allow_network", "allow_docs_apply"];
    if !allowed.contains(&key) {
        anyhow::bail!("不支持的权限开关: {}", key);
    }
    permissions.insert(
        serde_yaml::Value::String(key.to_string()),
        serde_yaml::Value::Bool(enabled),
    );
    atomic_write(&path, serde_yaml::to_string(&value)?.as_bytes())?;
    load_or_default(project_root)
}

/// CJK 感知的 token 估算：ASCII 约 1/4 token，CJK 约 1 token，留 20% 安全系数。
/// 全局唯一实现，供上下文预算、模型输入上限与日预算共用。
pub fn estimate_tokens(text: &str) -> usize {
    if text.is_empty() {
        return 1;
    }
    let units = text
        .chars()
        .map(|character| {
            if character.is_ascii() {
                0.25
            } else if ('\u{3400}'..='\u{9fff}').contains(&character)
                || ('\u{ac00}'..='\u{d7af}').contains(&character)
            {
                1.0
            } else {
                0.5
            }
        })
        .sum::<f64>();
    ((units * 1.2).ceil() as usize).max(1)
}

/// 同目录临时文件 + sync_all + persist，避免崩溃留下截断文件。
/// 由 memory/core/policy 共用，防止各 crate 各写一份实现。
pub fn atomic_write(path: &Path, content: &[u8]) -> Result<()> {
    let parent = path.parent().context("原子写入目标缺少父目录")?;
    fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .with_context(|| format!("无法创建同目录临时文件: {}", parent.display()))?;
    temporary.write_all(content)?;
    temporary.as_file_mut().sync_all()?;
    temporary
        .persist(path)
        .map_err(|error| error.error)
        .with_context(|| format!("无法原子替换文件: {}", path.display()))?;
    Ok(())
}

pub fn check_write_path(
    project_root: &Path,
    target: &str,
    level: PermissionLevel,
) -> Result<PolicyCheck> {
    let policy = load_or_default(project_root)?;
    Ok(check_write_path_with_policy(&policy, target, level))
}

pub fn check_model_call(project_root: &Path, level: PermissionLevel) -> Result<PolicyCheck> {
    let policy = load_or_default(project_root)?;
    let permissions = &policy.permissions;
    // 模型调用是本项目唯一的联网行为，两个开关必须同时启用。
    let allowed = level >= PermissionLevel::ModelCall
        && permissions.allow_model_call
        && permissions.allow_network;
    let reason = if allowed {
        "允许模型调用".to_string()
    } else if !permissions.allow_model_call {
        "模型调用未授权".to_string()
    } else {
        "模型联网未授权：请同时启用 allow_model_call 与 allow_network".to_string()
    };
    Ok(PolicyCheck {
        allowed,
        reason,
        normalized_path: "model_call".to_string(),
    })
}

pub fn check_write_path_with_policy(
    policy: &PolicyConfig,
    target: &str,
    level: PermissionLevel,
) -> PolicyCheck {
    let normalized = normalize_path(target);

    if has_parent_component(&normalized) {
        return denied(normalized, "路径包含 ..");
    }

    if is_denied_path(policy, &normalized) {
        return denied(normalized, "路径命中 denied_paths");
    }

    if normalized.starts_with("docs/") && level < PermissionLevel::DocsWrite {
        return denied(normalized, "写 docs 需要 DocsWrite 权限");
    }

    let allowed = policy
        .permissions
        .write_scopes
        .iter()
        .any(|scope| path_in_scope(&normalized, scope));

    if allowed {
        PolicyCheck {
            allowed: true,
            reason: "路径在允许写入范围内".to_string(),
            normalized_path: normalized,
        }
    } else {
        denied(normalized, "路径不在允许写入范围内")
    }
}

pub fn default_policy() -> PolicyConfig {
    PolicyConfig {
        schema_version: 1,
        permissions: PermissionConfig {
            default_level: PermissionLevel::LocalKnowledgeWrite,
            read_scope: vec![".".to_string()],
            write_scopes: vec![".cyclaw".to_string(), "docs".to_string()],
            denied_paths: vec![
                ".env".to_string(),
                ".env.*".to_string(),
                "**/*.pem".to_string(),
                "**/*.key".to_string(),
                "**/id_rsa".to_string(),
                ".git".to_string(),
                "node_modules".to_string(),
                "target".to_string(),
            ],
            allow_model_call: false,
            allow_network: false,
            allow_docs_apply: false,
        },
        model_policy: ModelPolicy {
            max_context_chars: 30000,
            allow_source_snippets: false,
            allow_config_snippets: true,
            redact_secrets: true,
            max_concurrent_calls: 1,
            request_timeout_seconds: 30,
            max_retries: 2,
            min_interval_millis: 100,
            cache_model_responses: false,
            max_input_tokens: default_model_input_tokens(),
            max_output_tokens: default_model_output_tokens(),
            daily_token_budget: default_daily_model_tokens(),
            retry_base_delay_seconds: default_retry_base_delay_seconds(),
            retry_max_attempts: default_retry_max_attempts(),
            retry_max_backoff_seconds: default_retry_max_backoff_seconds(),
            review_critic_enabled: false,
        },
        automation: AutomationPolicy {},
    }
}

fn policy_from_yaml(value: serde_yaml::Value) -> PolicyConfig {
    let mut policy = default_policy();
    if let Some(schema_version) = value.get("schema_version").and_then(|value| value.as_u64()) {
        policy.schema_version = schema_version as u32;
    }
    if let Some(permissions) = value.get("permissions") {
        // 补齐此前「CLI 会显示、配置却不生效」的字段。
        if let Some(default_level) = permissions
            .get("default_level")
            .and_then(|value| serde_yaml::from_value::<PermissionLevel>(value.clone()).ok())
        {
            policy.permissions.default_level = default_level;
        }
        if let Some(read_scope) = permissions
            .get("read_scope")
            .and_then(|value| value.as_sequence())
        {
            policy.permissions.read_scope = read_scope
                .iter()
                .filter_map(|value| value.as_str().map(ToString::to_string))
                .collect();
        }
        if let Some(denied_paths) = permissions
            .get("denied_paths")
            .and_then(|value| value.as_sequence())
        {
            policy.permissions.denied_paths = denied_paths
                .iter()
                .filter_map(|value| value.as_str().map(ToString::to_string))
                .collect();
        }
        if let Some(write_scopes) = permissions
            .get("write_scopes")
            .and_then(|value| value.as_sequence())
        {
            policy.permissions.write_scopes = write_scopes
                .iter()
                .filter_map(|value| value.as_str().map(ToString::to_string))
                .collect();
        }
        if let Some(allow_model_call) = permissions
            .get("allow_model_call")
            .and_then(|value| value.as_bool())
        {
            policy.permissions.allow_model_call = allow_model_call;
        }
        if let Some(allow_network) = permissions
            .get("allow_network")
            .and_then(|value| value.as_bool())
        {
            policy.permissions.allow_network = allow_network;
        }
        if let Some(allow_docs_apply) = permissions
            .get("allow_docs_apply")
            .and_then(|value| value.as_bool())
        {
            policy.permissions.allow_docs_apply = allow_docs_apply;
        }
    }
    if let Some(model_policy) = value.get("model_policy") {
        if let Some(value) = model_policy
            .get("max_context_chars")
            .and_then(|value| value.as_u64())
        {
            policy.model_policy.max_context_chars = value as usize;
        }
        if let Some(value) = model_policy
            .get("allow_source_snippets")
            .and_then(|value| value.as_bool())
        {
            policy.model_policy.allow_source_snippets = value;
        }
        if let Some(value) = model_policy
            .get("allow_config_snippets")
            .and_then(|value| value.as_bool())
        {
            policy.model_policy.allow_config_snippets = value;
        }
        if let Some(value) = model_policy
            .get("redact_secrets")
            .and_then(|value| value.as_bool())
        {
            policy.model_policy.redact_secrets = value;
        }
        if let Some(value) = model_policy
            .get("max_concurrent_calls")
            .and_then(|value| value.as_u64())
        {
            policy.model_policy.max_concurrent_calls = value.max(1) as usize;
        }
        if let Some(value) = model_policy
            .get("request_timeout_seconds")
            .and_then(|value| value.as_u64())
        {
            policy.model_policy.request_timeout_seconds = value.max(1);
        }
        if let Some(value) = model_policy
            .get("max_retries")
            .and_then(|value| value.as_u64())
        {
            policy.model_policy.max_retries = value as usize;
        }
        if let Some(value) = model_policy
            .get("min_interval_millis")
            .and_then(|value| value.as_u64())
        {
            policy.model_policy.min_interval_millis = value;
        }
        if let Some(value) = model_policy
            .get("cache_model_responses")
            .and_then(|value| value.as_bool())
        {
            policy.model_policy.cache_model_responses = value;
        }
        if let Some(value) = model_policy
            .get("max_input_tokens")
            .and_then(|value| value.as_u64())
        {
            policy.model_policy.max_input_tokens = value.max(256) as usize;
        }
        if let Some(value) = model_policy
            .get("max_output_tokens")
            .and_then(|value| value.as_u64())
        {
            policy.model_policy.max_output_tokens = value.max(64) as usize;
        }
        if let Some(value) = model_policy
            .get("daily_token_budget")
            .and_then(|value| value.as_u64())
        {
            policy.model_policy.daily_token_budget = value.max(1) as usize;
        }
        if let Some(value) = model_policy
            .get("retry_base_delay_seconds")
            .and_then(|value| value.as_i64())
        {
            policy.model_policy.retry_base_delay_seconds = value.max(0);
        }
        if let Some(value) = model_policy
            .get("retry_max_attempts")
            .and_then(|value| value.as_u64())
        {
            policy.model_policy.retry_max_attempts = value.max(1) as usize;
        }
        if let Some(value) = model_policy
            .get("retry_max_backoff_seconds")
            .and_then(|value| value.as_i64())
        {
            policy.model_policy.retry_max_backoff_seconds = value.max(1);
        }
        if let Some(value) = model_policy
            .get("review_critic_enabled")
            .and_then(|value| value.as_bool())
        {
            policy.model_policy.review_critic_enabled = value;
        }
    }
    policy
}

fn is_denied_path(policy: &PolicyConfig, normalized: &str) -> bool {
    policy.permissions.denied_paths.iter().any(|pattern| {
        normalized == pattern
            || normalized.starts_with(&format!("{}/", pattern.trim_end_matches('/')))
            || (pattern.starts_with("**/*.")
                && normalized.ends_with(pattern.trim_start_matches("**/*")))
            || (pattern.ends_with(".*") && normalized.starts_with(pattern.trim_end_matches(".*")))
    })
}

fn path_in_scope(path: &str, scope: &str) -> bool {
    let normalized_scope = normalize_path(scope).trim_end_matches('/').to_string();
    // "." 是项目根的自然写法，表示允许项目内全部路径。
    if normalized_scope.is_empty() || normalized_scope == "." {
        return true;
    }
    path == normalized_scope || path.starts_with(&format!("{}/", normalized_scope))
}

fn normalize_path(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches("./").to_string()
}

fn has_parent_component(path: &str) -> bool {
    Path::new(&path.replace('\\', "/"))
        .components()
        .any(|component| component == Component::ParentDir)
}

fn denied(normalized_path: String, reason: &str) -> PolicyCheck {
    PolicyCheck {
        allowed: false,
        reason: reason.to_string(),
        normalized_path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Barrier};

    #[test]
    fn empty_lock_file_is_not_stale_within_grace_period() {
        let temp = tempfile::tempdir().unwrap();
        let lock_dir = temp.path().join(CYCLE_DIR).join(LOCK_DIR);
        fs::create_dir_all(&lock_dir).unwrap();
        fs::write(lock_dir.join("watch.lock"), "").unwrap();

        assert!(lock_exists(temp.path(), "watch"));
        let error = acquire_lock(temp.path(), "watch", Duration::from_millis(10)).unwrap_err();
        assert!(error.to_string().contains("获取项目锁超时"));
    }

    #[test]
    fn lock_of_exited_process_is_stale_and_reacquirable() {
        let temp = tempfile::tempdir().unwrap();
        let lock_dir = temp.path().join(CYCLE_DIR).join(LOCK_DIR);
        fs::create_dir_all(&lock_dir).unwrap();
        // 构造一个不可能存在的进程 pid，模拟 Observer 被强杀后残留的锁。
        fs::write(lock_dir.join("observer.lock"), "99999999:ff-ff").unwrap();

        assert!(!lock_exists(temp.path(), "observer"));
        let _lock = acquire_lock(temp.path(), "observer", Duration::from_secs(1))
            .expect("已退出进程的残留锁应可重新获取");
    }

    #[test]
    fn dropping_lock_does_not_remove_a_replaced_lock() {
        let temp = tempfile::tempdir().unwrap();
        let lock = acquire_lock(temp.path(), "watch", Duration::from_secs(1)).unwrap();
        let path = temp
            .path()
            .join(CYCLE_DIR)
            .join(LOCK_DIR)
            .join("watch.lock");
        fs::write(&path, "99999999:ff-ff").unwrap();

        drop(lock);
        assert!(path.exists(), "不得删除已被他人重建的锁");
    }

    #[test]
    fn concurrent_acquire_allows_only_one_owner() {
        let temp = tempfile::tempdir().unwrap();
        for round in 0..200 {
            let start = Arc::new(Barrier::new(2));
            let release = Arc::new(Barrier::new(2));
            let root = Arc::new(temp.path().to_path_buf());
            let handles = (0..2)
                .map(|_| {
                    let start = Arc::clone(&start);
                    let release = Arc::clone(&release);
                    let root = Arc::clone(&root);
                    thread::spawn(move || {
                        start.wait();
                        match acquire_lock(&root, "policy", Duration::from_millis(10)) {
                            Ok(lock) => {
                                release.wait();
                                drop(lock);
                                true
                            }
                            Err(_) => {
                                release.wait();
                                false
                            }
                        }
                    })
                })
                .collect::<Vec<_>>();
            let owners = handles
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .filter(|owned| *owned)
                .count();
            assert_eq!(owners, 1, "第 {} 轮出现多个锁持有者", round);
        }
    }

    #[test]
    fn model_call_requires_both_switches() {
        let temp = tempfile::tempdir().unwrap();
        assert!(
            !check_model_call(temp.path(), PermissionLevel::ModelCall)
                .unwrap()
                .allowed
        );
        set_permission(temp.path(), "allow_model_call", true).unwrap();
        let check = check_model_call(temp.path(), PermissionLevel::ModelCall).unwrap();
        assert!(!check.allowed);
        assert!(check.reason.contains("allow_network"));

        set_permission(temp.path(), "allow_network", true).unwrap();
        assert!(
            check_model_call(temp.path(), PermissionLevel::ModelCall)
                .unwrap()
                .allowed
        );
    }

    #[test]
    fn yaml_denied_paths_and_root_scope_take_effect() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(policy_path(temp.path()).parent().unwrap()).unwrap();
        fs::write(
            policy_path(temp.path()),
            r#"
schema_version: 1
permissions:
  default_level: model_call
  read_scope: ["."]
  write_scopes: ["."]
  denied_paths: ["secret.md", "**/*.pem"]
  allow_model_call: false
  allow_network: false
  allow_docs_apply: false
model_policy: {}
automation: {}
"#,
        )
        .unwrap();

        let policy = load_or_default(temp.path()).unwrap();
        assert_eq!(policy.permissions.default_level, PermissionLevel::ModelCall);
        assert_eq!(
            policy.permissions.denied_paths,
            vec!["secret.md", "**/*.pem"]
        );
        assert!(
            check_write_path_with_policy(&policy, "docs/a.md", PermissionLevel::DocsWrite).allowed
        );
        assert!(
            !check_write_path_with_policy(&policy, "secret.md", PermissionLevel::DocsWrite).allowed
        );
        assert!(
            !check_write_path_with_policy(&policy, "docs/a/../b.md", PermissionLevel::DocsWrite)
                .allowed
        );
        assert!(
            check_write_path_with_policy(&policy, "docs/v1..2.md", PermissionLevel::DocsWrite)
                .allowed
        );
    }

    #[test]
    fn default_policy_allows_cyclaw_writes() {
        let policy = default_policy();
        let result = check_write_path_with_policy(
            &policy,
            ".cyclaw/agent-runs/run.json",
            PermissionLevel::LocalKnowledgeWrite,
        );

        assert!(result.allowed);
    }

    #[test]
    fn docs_write_requires_docs_level() {
        let policy = default_policy();
        let result = check_write_path_with_policy(
            &policy,
            "docs/api.md",
            PermissionLevel::LocalKnowledgeWrite,
        );

        assert!(!result.allowed);
    }

    #[test]
    fn denied_paths_are_blocked() {
        let policy = default_policy();
        let result = check_write_path_with_policy(&policy, ".env", PermissionLevel::DocsWrite);

        assert!(!result.allowed);
    }

    #[test]
    fn retry_policy_defaults_match_events_constants() {
        let policy = default_policy();
        // 两侧默认值必须一致，events 的 new_retry_task 使用自身常量初始化。
        assert_eq!(
            policy.model_policy.retry_base_delay_seconds,
            cyclaw_events::RETRY_BASE_DELAY_SECONDS
        );
        assert_eq!(
            policy.model_policy.retry_max_attempts,
            cyclaw_events::RETRY_MAX_ATTEMPTS
        );
        assert_eq!(
            policy.model_policy.retry_max_backoff_seconds,
            cyclaw_events::RETRY_MAX_BACKOFF_SECONDS
        );
    }

    #[test]
    fn retry_policy_is_overridable_from_yaml() {
        let value: serde_yaml::Value = serde_yaml::from_str(
            r#"
model_policy:
  retry_base_delay_seconds: 5
  retry_max_attempts: 2
  retry_max_backoff_seconds: 600
"#,
        )
        .unwrap();
        let policy = policy_from_yaml(value);
        assert_eq!(policy.model_policy.retry_base_delay_seconds, 5);
        assert_eq!(policy.model_policy.retry_max_attempts, 2);
        assert_eq!(policy.model_policy.retry_max_backoff_seconds, 600);
    }

    #[test]
    fn review_critic_disabled_by_default_and_overridable() {
        // 默认关闭：单角色成本不变
        assert!(!default_policy().model_policy.review_critic_enabled);

        let value: serde_yaml::Value = serde_yaml::from_str(
            r#"
model_policy:
  review_critic_enabled: true
"#,
        )
        .unwrap();
        assert!(policy_from_yaml(value).model_policy.review_critic_enabled);
    }
}
