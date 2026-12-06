use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use cyclaw_events::{
    ModelCallRecord, ModelCallStatus, TraceSpanKind, TraceSpanStatus, append_model_call,
    append_trace_span, new_id, new_span_id, new_trace_id, new_trace_span,
};
use cyclaw_policy::{
    PermissionLevel, acquire_lock, check_model_call, estimate_tokens, load_or_default,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tempfile::NamedTempFile;

/// 模型调用明细中 prompt / response / 错误摘要的最大保留字符数。
const MODEL_CALL_PREVIEW_CHARS: usize = 240;

const CYCLE_DIR: &str = ".cyclaw";
const MODEL_CONFIG_FILE: &str = "model-providers.yaml";
const MODEL_CACHE_FILE: &str = "cache/model-cache.json";

#[derive(Debug, Clone)]
pub struct AddProviderOptions {
    pub project_root: PathBuf,
    pub name: String,
    pub base_url: String,
    pub model: String,
    pub api_key_env: String,
    pub thinking_enabled: bool,
    pub set_active: bool,
    /// 请求失败时自动降级使用的备用 Provider。
    pub fallback_provider: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TestProviderOptions {
    pub project_root: PathBuf,
    pub name: String,
    pub prompt: String,
    /// 链路追踪上下文；None 时为本次调用生成独立 trace。
    pub trace: Option<TraceContext>,
}

/// 调用方贯通的链路上下文：trace_id 由上层任务生成，模型调用作为其子 span。
#[derive(Debug, Clone)]
pub struct TraceContext {
    pub trace_id: String,
    pub parent_span_id: Option<String>,
    pub phase: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelProvidersConfig {
    pub schema_version: u32,
    pub active_provider: Option<String>,
    pub providers: BTreeMap<String, ModelProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelProviderConfig {
    pub provider_type: ModelProviderType,
    pub base_url: String,
    pub model: String,
    pub api_key_env: String,
    #[serde(default)]
    pub thinking_enabled: bool,
    /// 主 Provider 请求失败时自动降级使用的备用 Provider 名称。
    #[serde(default)]
    pub fallback_provider: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ModelProviderType {
    OpenAiCompatible,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AddProviderResult {
    pub config_path: PathBuf,
    pub provider: ModelProviderConfig,
    pub active_provider: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListProvidersResult {
    pub config_path: PathBuf,
    pub active_provider: Option<String>,
    pub providers: BTreeMap<String, ModelProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TestProviderResult {
    pub provider_name: String,
    pub model: String,
    pub response: String,
    pub input_tokens: usize,
    pub output_tokens: usize,
    pub total_tokens: usize,
    pub latency_millis: u128,
    pub cache_hit: bool,
    #[serde(default)]
    pub trace_id: Option<String>,
    #[serde(default)]
    pub span_id: Option<String>,
    /// 非 None 表示本次结果来自从该 Provider 降级切换后的备用 Provider。
    #[serde(default)]
    pub fallback_from: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelUsage {
    pub date: String,
    pub calls: usize,
    pub input_tokens: usize,
    pub output_tokens: usize,
    pub total_tokens: usize,
    #[serde(default)]
    pub reserved_tokens: usize,
    #[serde(default)]
    pub reservation_updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UseProviderResult {
    pub config_path: PathBuf,
    pub active_provider: String,
}

pub fn add_provider(options: AddProviderOptions) -> Result<AddProviderResult> {
    ensure_directory(&options.project_root)?;
    let config_path = config_path(&options.project_root);
    let mut config = read_config(&options.project_root)?;
    let provider = ModelProviderConfig {
        provider_type: ModelProviderType::OpenAiCompatible,
        base_url: normalize_base_url(&options.base_url),
        model: options.model,
        api_key_env: options.api_key_env,
        thinking_enabled: options.thinking_enabled,
        fallback_provider: options.fallback_provider,
    };

    config
        .providers
        .insert(options.name.clone(), provider.clone());
    if options.set_active || config.active_provider.is_none() {
        config.active_provider = Some(options.name);
    }

    write_config(&config_path, &config)?;
    enable_model_permissions(&options.project_root)?;

    Ok(AddProviderResult {
        config_path,
        provider,
        active_provider: config.active_provider,
    })
}

pub fn list_providers(project_root: PathBuf) -> Result<ListProvidersResult> {
    ensure_directory(&project_root)?;
    let config_path = config_path(&project_root);
    let config = read_config(&project_root)?;

    Ok(ListProvidersResult {
        config_path,
        active_provider: config.active_provider,
        providers: config.providers,
    })
}

pub fn use_provider(project_root: PathBuf, name: &str) -> Result<UseProviderResult> {
    ensure_directory(&project_root)?;
    let config_path = config_path(&project_root);
    let mut config = read_config(&project_root)?;
    if !config.providers.contains_key(name) {
        anyhow::bail!("未找到模型 Provider: {}", name);
    }
    config.active_provider = Some(name.to_string());
    write_config(&config_path, &config)?;
    Ok(UseProviderResult {
        config_path,
        active_provider: name.to_string(),
    })
}

pub fn test_provider(options: TestProviderOptions) -> Result<TestProviderResult> {
    ensure_directory(&options.project_root)?;
    let policy = load_or_default(&options.project_root)?;
    let _lock = acquire_model_slot(
        &options.project_root,
        policy.model_policy.max_concurrent_calls,
        Duration::from_secs(policy.model_policy.request_timeout_seconds.max(5)),
    )?;
    let policy_check = check_model_call(&options.project_root, PermissionLevel::ModelCall)?;
    if !policy_check.allowed {
        anyhow::bail!("权限拒绝模型调用: {}", policy_check.reason);
    }
    let config = read_config(&options.project_root)?;
    let Some(provider) = config.providers.get(&options.name) else {
        anyhow::bail!("未找到模型 Provider: {}", options.name);
    };

    let prompt = if policy.model_policy.redact_secrets {
        redact_sensitive_text(&options.prompt)
    } else {
        options.prompt.clone()
    };

    // 可观测性上下文：外部传入 trace 时沿用其 trace_id 并挂到父 span 下，
    // 否则为本次调用生成独立链路，保证每次推理都可以被回放。
    let (trace_id, parent_span_id, phase) = match &options.trace {
        Some(context) => (
            context.trace_id.clone(),
            context.parent_span_id.clone(),
            context.phase.clone(),
        ),
        None => (new_trace_id(), None, None),
    };

    let invoke = |name: &str, provider: &ModelProviderConfig, fallback_from: Option<&str>| {
        invoke_provider(
            &options.project_root,
            name,
            provider,
            &prompt,
            &policy,
            &trace_id,
            parent_span_id.as_deref(),
            phase.as_deref(),
            fallback_from,
        )
    };

    match invoke(&options.name, provider, None) {
        Ok(result) => Ok(result),
        Err(main_error) => {
            let Some((fallback_name, fallback_provider)) = resolve_fallback(
                &config.providers,
                &options.name,
                provider.fallback_provider.as_deref(),
            ) else {
                return Err(main_error);
            };
            // 备用 Provider 同样失败时保留主错误；两次失败均已写入推理明细。
            match invoke(fallback_name, fallback_provider, Some(&options.name)) {
                Ok(mut result) => {
                    result.fallback_from = Some(options.name.clone());
                    Ok(result)
                }
                Err(_) => Err(main_error),
            }
        }
    }
}

/// 解析备用 Provider：未配置或指向自身时返回 None（不降级）。
fn resolve_fallback<'a>(
    providers: &'a BTreeMap<String, ModelProviderConfig>,
    name: &str,
    fallback_provider: Option<&str>,
) -> Option<(&'a str, &'a ModelProviderConfig)> {
    let fallback_name = fallback_provider?;
    if fallback_name == name {
        return None;
    }
    providers
        .get_key_value(fallback_name)
        .map(|(key, provider)| (key.as_str(), provider))
}

/// 对指定 Provider 执行一次完整调用：缓存、限流、预算、调用与留痕。
#[allow(clippy::too_many_arguments)]
fn invoke_provider(
    project_root: &Path,
    name: &str,
    provider: &ModelProviderConfig,
    prompt: &str,
    policy: &cyclaw_policy::PolicyConfig,
    trace_id: &str,
    parent_span_id: Option<&str>,
    phase: Option<&str>,
    fallback_from: Option<&str>,
) -> Result<TestProviderResult> {
    let cache_key = cache_key(name, provider, prompt);
    let started_at = chrono::Utc::now().to_rfc3339();
    let span_id = new_span_id();

    if policy.model_policy.cache_model_responses
        && let Some(response) = read_cached_response(project_root, &cache_key)?
    {
        let input_tokens = estimate_tokens(prompt);
        record_model_call_outcome(
            project_root,
            trace_id,
            &span_id,
            parent_span_id,
            name,
            &provider.model,
            phase,
            ModelCallStatus::CacheHit,
            input_tokens,
            0,
            input_tokens,
            0,
            0,
            Some(prompt),
            Some(&response),
            None,
            &started_at,
            fallback_from,
        );
        return Ok(TestProviderResult {
            provider_name: name.to_string(),
            model: provider.model.clone(),
            response,
            input_tokens,
            output_tokens: 0,
            total_tokens: input_tokens,
            latency_millis: 0,
            cache_hit: true,
            trace_id: Some(trace_id.to_string()),
            span_id: Some(span_id),
            fallback_from: fallback_from.map(ToString::to_string),
        });
    }

    let estimated_input = estimate_tokens(prompt);
    if estimated_input > policy.model_policy.max_input_tokens {
        anyhow::bail!(
            "模型输入超过上限: {} > {} tokens",
            estimated_input,
            policy.model_policy.max_input_tokens
        );
    }
    let api_key = std::env::var(&provider.api_key_env)
        .with_context(|| format!("环境变量未设置: {}", provider.api_key_env))?;
    enforce_min_interval(project_root, policy.model_policy.min_interval_millis)?;
    let reserved_tokens = reserve_daily_budget(project_root, policy, estimated_input)?;
    let started = Instant::now();
    let attempt = match test_openai_compatible(
        provider,
        &api_key,
        prompt,
        Duration::from_secs(policy.model_policy.request_timeout_seconds.max(1)),
        policy.model_policy.max_retries,
        policy.model_policy.max_output_tokens,
    ) {
        Ok(attempt) => attempt,
        Err(failure) => {
            let _ = release_reserved_usage(project_root, reserved_tokens);
            let latency_millis = started.elapsed().as_millis();
            record_model_call_outcome(
                project_root,
                trace_id,
                &span_id,
                parent_span_id,
                name,
                &provider.model,
                phase,
                ModelCallStatus::Error,
                0,
                0,
                0,
                latency_millis,
                failure.attempts,
                Some(prompt),
                None,
                Some(&failure.message),
                &started_at,
                fallback_from,
            );
            return Err(anyhow::anyhow!(failure.message));
        }
    };
    let completion = attempt.completion;
    let latency_millis = started.elapsed().as_millis();
    let input_tokens = completion.input_tokens.unwrap_or(estimated_input);
    let output_tokens = completion
        .output_tokens
        .unwrap_or_else(|| estimate_tokens(&completion.response));
    let total_tokens = completion
        .total_tokens
        .unwrap_or(input_tokens.saturating_add(output_tokens));
    if let Err(error) = record_usage(
        project_root,
        input_tokens,
        output_tokens,
        total_tokens,
        reserved_tokens,
    ) {
        let _ = release_reserved_usage(project_root, reserved_tokens);
        return Err(error);
    }
    if policy.model_policy.cache_model_responses {
        write_cached_response(project_root, &cache_key, &completion.response)?;
    }
    record_model_call_outcome(
        project_root,
        trace_id,
        &span_id,
        parent_span_id,
        name,
        &provider.model,
        phase,
        ModelCallStatus::Success,
        input_tokens,
        output_tokens,
        total_tokens,
        latency_millis,
        attempt.attempts,
        Some(prompt),
        Some(&completion.response),
        None,
        &started_at,
        fallback_from,
    );

    Ok(TestProviderResult {
        provider_name: name.to_string(),
        model: provider.model.clone(),
        response: completion.response,
        input_tokens,
        output_tokens,
        total_tokens,
        latency_millis,
        cache_hit: false,
        trace_id: Some(trace_id.to_string()),
        span_id: Some(span_id),
        fallback_from: fallback_from.map(ToString::to_string),
    })
}

/// 把一次模型调用的结果写入 model-calls 与 traces 两条日志；
/// 观测写入失败不阻断主链路，仅丢弃本次明细。
#[allow(clippy::too_many_arguments)]
fn record_model_call_outcome(
    project_root: &Path,
    trace_id: &str,
    span_id: &str,
    parent_span_id: Option<&str>,
    provider_name: &str,
    model: &str,
    phase: Option<&str>,
    status: ModelCallStatus,
    input_tokens: usize,
    output_tokens: usize,
    total_tokens: usize,
    latency_millis: u128,
    attempts: usize,
    prompt: Option<&str>,
    response: Option<&str>,
    error_summary: Option<&str>,
    started_at: &str,
    fallback_from: Option<&str>,
) {
    let finished_at = chrono::Utc::now().to_rfc3339();
    let record = ModelCallRecord {
        schema_version: 1,
        id: new_id("model_call"),
        trace_id: Some(trace_id.to_string()),
        span_id: Some(span_id.to_string()),
        provider: provider_name.to_string(),
        model: model.to_string(),
        phase: phase.map(ToString::to_string),
        status: status.clone(),
        input_tokens,
        output_tokens,
        total_tokens,
        latency_millis,
        attempts,
        prompt_preview: prompt.and_then(preview_text),
        response_preview: response.and_then(preview_text),
        error_summary: error_summary
            .map(|value| value.chars().take(MODEL_CALL_PREVIEW_CHARS).collect()),
        fallback_from: fallback_from.map(ToString::to_string),
        started_at: started_at.to_string(),
        finished_at,
    };
    let _ = append_model_call(project_root, &record);

    let span_status = match status {
        ModelCallStatus::Error => TraceSpanStatus::Error,
        ModelCallStatus::Success | ModelCallStatus::CacheHit => TraceSpanStatus::Ok,
    };
    let span = new_trace_span(
        trace_id,
        span_id,
        parent_span_id.map(ToString::to_string),
        "model_call",
        TraceSpanKind::ModelInference,
        "cyclaw-model",
        span_status,
        started_at.to_string(),
        chrono::Utc::now().to_rfc3339(),
        json!({
            "span_id": span_id,
            "provider": provider_name,
            "model": model,
            "phase": phase,
            "status": record.status,
            "input_tokens": input_tokens,
            "output_tokens": output_tokens,
            "total_tokens": total_tokens,
            "latency_millis": latency_millis,
            "attempts": attempts,
            "cache_hit": record.status == ModelCallStatus::CacheHit,
            "fallback_from": fallback_from,
        }),
    );
    let _ = append_trace_span(project_root, &span);
}

fn preview_text(text: &str) -> Option<String> {
    let preview: String = text.trim().chars().take(MODEL_CALL_PREVIEW_CHARS).collect();
    (!preview.is_empty()).then_some(preview)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ModelCacheEntry {
    key: String,
    created_at: String,
    response: String,
}

fn cache_key(name: &str, provider: &ModelProviderConfig, prompt: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    name.hash(&mut hasher);
    provider.base_url.hash(&mut hasher);
    provider.model.hash(&mut hasher);
    provider.thinking_enabled.hash(&mut hasher);
    prompt.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn cache_path(project_root: &Path) -> PathBuf {
    project_root.join(CYCLE_DIR).join(MODEL_CACHE_FILE)
}

fn read_cached_response(project_root: &Path, key: &str) -> Result<Option<String>> {
    let path = cache_path(project_root);
    if !path.exists() {
        return Ok(None);
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("无法读取模型缓存: {}", path.display()))?;
    let entries: Vec<ModelCacheEntry> = serde_json::from_str(&content).unwrap_or_default();
    Ok(entries
        .into_iter()
        .find(|entry| entry.key == key)
        .map(|entry| entry.response))
}

fn write_cached_response(project_root: &Path, key: &str, response: &str) -> Result<()> {
    let path = cache_path(project_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut entries: Vec<ModelCacheEntry> = if path.exists() {
        serde_json::from_str(&fs::read_to_string(&path)?).unwrap_or_default()
    } else {
        Vec::new()
    };
    entries.retain(|entry| entry.key != key);
    entries.push(ModelCacheEntry {
        key: key.to_string(),
        created_at: chrono::Utc::now().to_rfc3339(),
        response: response.to_string(),
    });
    const MAX_ENTRIES: usize = 128;
    if entries.len() > MAX_ENTRIES {
        let keep_from = entries.len() - MAX_ENTRIES;
        entries.drain(0..keep_from);
    }
    let parent = path.parent().context("模型缓存缺少父目录")?;
    let mut temporary = NamedTempFile::new_in(parent)?;
    serde_json::to_writer_pretty(&mut temporary, &entries)?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(&path)
        .map_err(|error| error.error)
        .with_context(|| format!("无法原子替换模型缓存: {}", path.display()))
        .map(|_| ())
}

pub fn config_path(project_root: &Path) -> PathBuf {
    project_root.join(CYCLE_DIR).join(MODEL_CONFIG_FILE)
}

fn read_config(project_root: &Path) -> Result<ModelProvidersConfig> {
    let path = config_path(project_root);
    if !path.exists() {
        return Ok(default_config());
    }

    let content = fs::read_to_string(&path)
        .with_context(|| format!("无法读取模型配置: {}", path.display()))?;
    Ok(serde_yaml::from_str(&content)?)
}

fn write_config(path: &Path, config: &ModelProvidersConfig) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("无法创建模型配置目录: {}", parent.display()))?;
    }

    let content = serde_yaml::to_string(config)?;
    fs::write(path, content).with_context(|| format!("无法写入模型配置: {}", path.display()))
}

fn enable_model_permissions(project_root: &Path) -> Result<()> {
    let config_path = project_root.join(CYCLE_DIR).join("config.yaml");
    if !config_path.exists() {
        return Ok(());
    }

    let content = fs::read_to_string(&config_path)
        .with_context(|| format!("无法读取 cyClaw 配置: {}", config_path.display()))?;
    let mut value: serde_yaml::Value = serde_yaml::from_str(&content)?;
    let mapping = value
        .as_mapping_mut()
        .with_context(|| format!("cyClaw 配置不是 YAML 对象: {}", config_path.display()))?;
    let permissions_key = serde_yaml::Value::String("permissions".to_string());
    let permissions = mapping
        .entry(permissions_key)
        .or_insert_with(|| serde_yaml::Value::Mapping(Default::default()));
    let permissions = permissions
        .as_mapping_mut()
        .with_context(|| "permissions 不是 YAML 对象")?;

    permissions.insert(
        serde_yaml::Value::String("allow_model_call".to_string()),
        serde_yaml::Value::Bool(true),
    );
    permissions.insert(
        serde_yaml::Value::String("allow_network".to_string()),
        serde_yaml::Value::Bool(true),
    );

    fs::write(&config_path, serde_yaml::to_string(&value)?)
        .with_context(|| format!("无法更新 cyClaw 配置: {}", config_path.display()))?;
    Ok(())
}

fn default_config() -> ModelProvidersConfig {
    ModelProvidersConfig {
        schema_version: 1,
        active_provider: None,
        providers: BTreeMap::new(),
    }
}

/// 仅在发送外部 Provider 前做保守脱敏；原始项目证据不被写回或覆盖。
fn redact_sensitive_text(input: &str) -> String {
    const SECRET_NAMES: &[&str] = &[
        "api_key", "apikey", "password", "secret", "token", "密码", "密钥", "令牌", "私钥", "口令",
        "凭据",
    ];
    let mut redact_next_value = false;
    let mut in_private_key = false;

    input
        .lines()
        .map(|line| {
            let lower = line.to_ascii_lowercase();

            if line.contains("-----BEGIN ") && lower.contains("private key-----") {
                in_private_key = true;
                redact_next_value = false;
                return "<已脱敏>".to_string();
            }
            if in_private_key {
                if lower.contains("private key-----") {
                    in_private_key = false;
                }
                return "<已脱敏>".to_string();
            }

            if SECRET_NAMES.iter().any(|name| lower.contains(name)) {
                let separator = ['=', ':', '：', '＝']
                    .iter()
                    .filter_map(|value| line.find(*value))
                    .min();
                if let Some(index) = separator {
                    let character = line[index..].chars().next().unwrap();
                    let end = index + character.len_utf8();
                    if line[end..].trim().is_empty() {
                        // `token:` 后没有值：YAML 多行写法，脱敏下一行。
                        redact_next_value = true;
                        return line.to_string();
                    }
                    redact_next_value = false;
                    return format!("{}<已脱敏>", &line[..end]);
                }
                // YAML 常见写法：键名单独一行，值在下一行。
                redact_next_value = true;
                return line.to_string();
            }
            if redact_next_value {
                redact_next_value = false;
                let indent = line.len() - line.trim_start().len();
                return format!("{}<已脱敏>", &line[..indent]);
            }

            redact_bare_credentials(line)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// 脱敏无键名的裸凭据：OpenAI/Anthropic key、AWS access key、JWT。
fn redact_bare_credentials(line: &str) -> String {
    const MARKERS: &[&str] = &["sk-", "AKIA", "eyJ"];
    let mut result = String::with_capacity(line.len());
    let mut cursor = 0;
    while cursor < line.len() {
        let rest = &line[cursor..];
        if MARKERS.iter().any(|marker| rest.starts_with(marker)) {
            result.push_str("<已脱敏>");
            cursor += rest.find(char::is_whitespace).unwrap_or(rest.len());
            continue;
        }
        let character = rest.chars().next().unwrap();
        result.push(character);
        cursor += character.len_utf8();
    }
    result
}

struct CompletionResult {
    response: String,
    input_tokens: Option<usize>,
    output_tokens: Option<usize>,
    total_tokens: Option<usize>,
}

/// 一次成功的推理调用结果与实际尝试次数，attempts 用于推理路径回放。
struct CompletionAttempt {
    completion: CompletionResult,
    attempts: usize,
}

/// 推理调用在重试耗尽或响应解析失败时的结构化失败信息。
struct ModelCallFailure {
    message: String,
    attempts: usize,
}

fn test_openai_compatible(
    provider: &ModelProviderConfig,
    api_key: &str,
    prompt: &str,
    timeout: Duration,
    max_retries: usize,
    max_output_tokens: usize,
) -> std::result::Result<CompletionAttempt, ModelCallFailure> {
    let endpoint = format!(
        "{}/chat/completions",
        provider.base_url.trim_end_matches('/')
    );
    let client = reqwest::blocking::Client::builder()
        .timeout(timeout)
        .build()
        .map_err(|error| ModelCallFailure {
            message: format!("无法创建 HTTP 客户端: {error}"),
            attempts: 0,
        })?;
    let request_body = json!({
        "model": provider.model,
        "messages": [
            {
                "role": "system",
                "content": "你是 cyClaw 的模型连通性测试助手。请直接回答，不要输出思考过程。"
            },
            {
                "role": "user",
                "content": prompt
            }
        ],
        "temperature": 0,
        "max_tokens": max_output_tokens,
        "thinking": {
            "type": if provider.thinking_enabled { "enabled" } else { "disabled" }
        }
    });
    let mut last_error = "模型请求失败".to_string();
    let mut response = None;
    let mut attempts = 0;
    for attempt in 0..=max_retries {
        attempts = attempt + 1;
        match client
            .post(&endpoint)
            .bearer_auth(api_key)
            .json(&request_body)
            .send()
        {
            Ok(candidate) if candidate.status().is_success() => {
                response = Some(candidate);
                break;
            }
            Ok(candidate) => {
                let status = candidate.status();
                let body = candidate.text().unwrap_or_default();
                last_error = format!("HTTP {} {}", status, body);
            }
            Err(error) => last_error = error.to_string(),
        }
        if attempt < max_retries {
            let backoff = 100_u64.saturating_mul(2_u64.saturating_pow(attempt.min(6) as u32));
            std::thread::sleep(Duration::from_millis(backoff));
        }
    }
    let Some(response) = response else {
        return Err(ModelCallFailure {
            message: format!("模型请求失败，已重试 {} 次: {}", max_retries, last_error),
            attempts,
        });
    };

    let value: serde_json::Value = response.json().map_err(|error| ModelCallFailure {
        message: format!("模型响应不是合法 JSON: {error}"),
        attempts,
    })?;

    let message = value
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"));

    let Some(content) = message
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .or_else(|| {
            message
                .and_then(|message| message.get("reasoning_content"))
                .and_then(|content| content.as_str())
        })
        .map(str::trim)
        .filter(|content| !content.is_empty())
    else {
        return Err(ModelCallFailure {
            message: format!("模型响应缺少 choices[0].message.content: {}", value),
            attempts,
        });
    };
    let usage = value.get("usage");
    Ok(CompletionAttempt {
        completion: CompletionResult {
            response: content.to_string(),
            input_tokens: usage
                .and_then(|v| v.get("prompt_tokens").and_then(|n| n.as_u64()))
                .map(|n| n as usize),
            output_tokens: usage
                .and_then(|v| v.get("completion_tokens").and_then(|n| n.as_u64()))
                .map(|n| n as usize),
            total_tokens: usage
                .and_then(|v| v.get("total_tokens").and_then(|n| n.as_u64()))
                .map(|n| n as usize),
        },
        attempts,
    })
}

fn usage_path(project_root: &Path) -> PathBuf {
    project_root.join(CYCLE_DIR).join("model-usage.json")
}

fn read_usage(project_root: &Path) -> ModelUsage {
    fs::read_to_string(usage_path(project_root))
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .filter(|usage: &ModelUsage| {
            usage.date == chrono::Utc::now().format("%Y-%m-%d").to_string()
        })
        .unwrap_or_else(|| ModelUsage {
            date: chrono::Utc::now().format("%Y-%m-%d").to_string(),
            calls: 0,
            input_tokens: 0,
            output_tokens: 0,
            total_tokens: 0,
            reserved_tokens: 0,
            reservation_updated_at: None,
        })
}

pub fn read_model_usage(project_root: &Path) -> ModelUsage {
    read_usage(project_root)
}

fn reserve_daily_budget(
    project_root: &Path,
    policy: &cyclaw_policy::PolicyConfig,
    estimated_input: usize,
) -> Result<usize> {
    let _lock = acquire_lock(project_root, "model-usage", Duration::from_secs(5))?;
    let mut usage = read_usage(project_root);
    if usage
        .reservation_updated_at
        .as_deref()
        .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
        .is_some_and(|time| {
            chrono::Utc::now()
                .signed_duration_since(time.with_timezone(&chrono::Utc))
                .num_hours()
                >= 2
        })
    {
        usage.reserved_tokens = 0;
        usage.reservation_updated_at = None;
    }
    let reserved_tokens = estimated_input.saturating_add(policy.model_policy.max_output_tokens);
    let projected = usage
        .total_tokens
        .saturating_add(usage.reserved_tokens)
        .saturating_add(reserved_tokens);
    if projected > policy.model_policy.daily_token_budget {
        anyhow::bail!(
            "模型日预算不足: 预计 {} tokens，预算 {} tokens",
            projected,
            policy.model_policy.daily_token_budget
        );
    }
    usage.reserved_tokens = usage.reserved_tokens.saturating_add(reserved_tokens);
    usage.reservation_updated_at = Some(chrono::Utc::now().to_rfc3339());
    write_usage(project_root, &usage)?;
    Ok(reserved_tokens)
}

fn record_usage(
    project_root: &Path,
    input_tokens: usize,
    output_tokens: usize,
    total_tokens: usize,
    reserved_tokens: usize,
) -> Result<()> {
    let _lock = acquire_lock(project_root, "model-usage", Duration::from_secs(5))?;
    let mut usage = read_usage(project_root);
    usage.calls = usage.calls.saturating_add(1);
    usage.input_tokens = usage.input_tokens.saturating_add(input_tokens);
    usage.output_tokens = usage.output_tokens.saturating_add(output_tokens);
    usage.total_tokens = usage.total_tokens.saturating_add(total_tokens);
    usage.reserved_tokens = usage.reserved_tokens.saturating_sub(reserved_tokens);
    if usage.reserved_tokens == 0 {
        usage.reservation_updated_at = None;
    }
    write_usage(project_root, &usage)
}

fn release_reserved_usage(project_root: &Path, reserved_tokens: usize) -> Result<()> {
    let _lock = acquire_lock(project_root, "model-usage", Duration::from_secs(5))?;
    let mut usage = read_usage(project_root);
    usage.reserved_tokens = usage.reserved_tokens.saturating_sub(reserved_tokens);
    if usage.reserved_tokens == 0 {
        usage.reservation_updated_at = None;
    }
    write_usage(project_root, &usage)
}

fn write_usage(project_root: &Path, usage: &ModelUsage) -> Result<()> {
    let path = usage_path(project_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut temporary = NamedTempFile::new_in(path.parent().unwrap())?;
    serde_json::to_writer_pretty(&mut temporary, usage)?;
    temporary.as_file().sync_all()?;
    temporary.persist(&path).map_err(|error| error.error)?;
    Ok(())
}

fn acquire_model_slot(
    project_root: &Path,
    max_slots: usize,
    timeout: Duration,
) -> Result<cyclaw_policy::ProjectLock> {
    let slot_count = max_slots.clamp(1, 32);
    let deadline = Instant::now() + timeout;
    loop {
        for slot in 0..slot_count {
            if let Ok(lock) = acquire_lock(
                project_root,
                &format!("model-{}", slot),
                Duration::from_millis(1),
            ) {
                return Ok(lock);
            }
        }
        if Instant::now() >= deadline {
            anyhow::bail!("模型并发队列等待超时，当前并发槽位: {}", slot_count);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn enforce_min_interval(project_root: &Path, interval_millis: u64) -> Result<()> {
    if interval_millis == 0 {
        return Ok(());
    }
    let path = project_root.join(CYCLE_DIR).join("model-rate.json");
    let now = std::time::SystemTime::now();
    if let Ok(content) = fs::read_to_string(&path)
        && let Ok(last_millis) = content.trim().parse::<u128>()
    {
        let current = now.duration_since(std::time::UNIX_EPOCH)?.as_millis();
        let elapsed = current.saturating_sub(last_millis);
        if elapsed < interval_millis as u128 {
            std::thread::sleep(Duration::from_millis(
                (interval_millis as u128 - elapsed) as u64,
            ));
        }
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let current = now.duration_since(std::time::UNIX_EPOCH)?.as_millis();
    fs::write(path, current.to_string())?;
    Ok(())
}

fn normalize_base_url(base_url: &str) -> String {
    base_url.trim_end_matches('/').to_string()
}

fn ensure_directory(path: &Path) -> Result<()> {
    if !path.is_dir() {
        anyhow::bail!("项目根目录不存在或不是目录: {}", path.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_provider_does_not_store_api_key() {
        let temp = tempfile::tempdir().unwrap();
        let result = add_provider(AddProviderOptions {
            project_root: temp.path().to_path_buf(),
            name: "deepseek".to_string(),
            base_url: "https://api.deepseek.com/".to_string(),
            model: "deepseek-v4-flash".to_string(),
            api_key_env: "DEEPSEEK_API_KEY".to_string(),
            thinking_enabled: false,
            set_active: true,
            fallback_provider: None,
        })
        .unwrap();

        let content = fs::read_to_string(result.config_path).unwrap();
        assert!(content.contains("DEEPSEEK_API_KEY"));
        assert!(!content.contains("sk-"));
        assert!(content.contains("thinking_enabled: false"));
        assert_eq!(result.provider.base_url, "https://api.deepseek.com");
    }

    #[test]
    fn use_provider_switches_active_provider() {
        let temp = tempfile::tempdir().unwrap();
        for name in ["first", "second"] {
            add_provider(AddProviderOptions {
                project_root: temp.path().to_path_buf(),
                name: name.to_string(),
                base_url: "https://example.com".to_string(),
                model: "example".to_string(),
                api_key_env: "EXAMPLE_API_KEY".to_string(),
                thinking_enabled: false,
                set_active: name == "first",
                fallback_provider: None,
            })
            .unwrap();
        }

        let result = use_provider(temp.path().to_path_buf(), "second").unwrap();
        assert_eq!(result.active_provider, "second");
        assert_eq!(
            list_providers(temp.path().to_path_buf())
                .unwrap()
                .active_provider,
            Some("second".to_string())
        );
    }

    #[test]
    fn redacts_chinese_keys_bare_credentials_and_multiline_values() {
        let input = concat!(
            "密码：supersecret\n",
            "api_key: sk-abcdef123456\n",
            "token:\n  abcdef\n",
            "-----BEGIN PRIVATE KEY-----\nMIIEvQexample\n-----END PRIVATE KEY-----\n",
            "key=AKIAIOSFODNN7EXAMPLE\n",
            "普通内容 123\n"
        );
        let redacted = redact_sensitive_text(input);
        assert!(redacted.contains("密码：<已脱敏>"));
        assert!(!redacted.contains("supersecret"));
        assert!(!redacted.contains("sk-abcdef123456"));
        assert!(!redacted.contains("abcdef\n"));
        assert!(!redacted.contains("MIIEvQexample"));
        assert!(!redacted.contains("AKIA"));
        assert!(redacted.contains("普通内容 123"));
    }

    #[test]
    fn estimates_tokens_with_cjk_aware_heuristic() {
        assert_eq!(estimate_tokens(""), 1);
        assert_eq!(estimate_tokens("12345678"), 3);
        assert_eq!(estimate_tokens("退款处理中"), 6);
        assert_eq!(estimate_tokens("hello 退款"), 5);
    }

    #[test]
    fn persists_daily_model_usage() {
        let temp = tempfile::tempdir().unwrap();
        record_usage(temp.path(), 10, 5, 15, 15).unwrap();
        let usage = read_model_usage(temp.path());
        assert_eq!(usage.calls, 1);
        assert_eq!(usage.input_tokens, 10);
        assert_eq!(usage.output_tokens, 5);
        assert_eq!(usage.total_tokens, 15);
    }

    #[test]
    fn fallback_resolution_rejects_missing_and_self_references() {
        let mut providers = BTreeMap::new();
        providers.insert(
            "primary".to_string(),
            ModelProviderConfig {
                provider_type: ModelProviderType::OpenAiCompatible,
                base_url: "https://example.com".to_string(),
                model: "example".to_string(),
                api_key_env: "EXAMPLE_API_KEY".to_string(),
                thinking_enabled: false,
                fallback_provider: None,
            },
        );
        providers.insert("backup".to_string(), providers["primary"].clone());

        // 正常降级
        let (name, provider) = resolve_fallback(&providers, "primary", Some("backup")).unwrap();
        assert_eq!(name, "backup");
        assert_eq!(provider.api_key_env, "EXAMPLE_API_KEY");
        // 指向自身：不降级
        assert!(resolve_fallback(&providers, "primary", Some("primary")).is_none());
        // 未配置：不降级
        assert!(resolve_fallback(&providers, "primary", None).is_none());
        // 备用名称不存在：不降级
        assert!(resolve_fallback(&providers, "primary", Some("ghost")).is_none());
    }

    #[test]
    fn add_provider_persists_fallback_configuration() {
        let temp = tempfile::tempdir().unwrap();
        add_provider(AddProviderOptions {
            project_root: temp.path().to_path_buf(),
            name: "primary".to_string(),
            base_url: "https://api.example.com".to_string(),
            model: "example".to_string(),
            api_key_env: "EXAMPLE_API_KEY".to_string(),
            thinking_enabled: false,
            set_active: true,
            fallback_provider: Some("backup".to_string()),
        })
        .unwrap();

        let providers = list_providers(temp.path().to_path_buf()).unwrap();
        assert_eq!(
            providers.providers["primary"].fallback_provider.as_deref(),
            Some("backup")
        );
    }
}
