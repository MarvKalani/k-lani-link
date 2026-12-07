use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EnhancementIndex {
    pub schema: u32,
    pub source: String,
    pub reviewed: String,
    pub packs: Vec<IndexPackEntry>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct IndexPackEntry {
    pub model_id: String,
    pub name: String,
    pub engines: Vec<String>,
    pub manifest: String,
    pub manifest_sha256: String,
    pub prompt_enhancer: String,
    pub prompt_enhancer_sha256: String,
    pub verified_rule_count: usize,
    pub has_lora: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct SamplingDefaults {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LoraMetadata {
    pub filename: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PromptEnhancerMeta {
    pub file: String,
    pub sha256: String,
    pub mode: String,
    pub enabled_by_default: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct VerifiedRule {
    pub id: String,
    pub title: String,
    pub applies_to: Vec<String>,
    pub rule: String,
    pub evidence_date: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EnhancementManifest {
    pub schema: u32,
    pub model_id: String,
    pub name: String,
    pub identity: String,
    pub engines: Vec<String>,
    #[serde(default)]
    pub sampling_defaults: SamplingDefaults,
    #[serde(default)]
    pub lora: Option<LoraMetadata>,
    pub prompt_enhancer: PromptEnhancerMeta,
    #[serde(default)]
    pub verified_rules: Vec<VerifiedRule>,
}

#[derive(Clone, Debug)]
pub struct EnhancementPack {
    pub manifest: EnhancementManifest,
    pub prompt_enhancer_text: String,
}

#[derive(Clone, Debug, Default)]
pub struct EnhancementStore {
    root: PathBuf,
    reviewed: String,
    packs: HashMap<String, EnhancementPack>,
}

fn sha256_text_hex(bytes: &[u8]) -> String {
    // Normalize CRLF -> LF so SHA-256 hashes of UTF-8 text packs remain stable across Windows checkouts.
    let mut hasher = Sha256::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' && i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
            i += 1;
            continue;
        }
        hasher.update([bytes[i]]);
        i += 1;
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

fn safe_relative(root: &Path, rel: &str) -> Result<PathBuf> {
    let candidate = Path::new(rel);
    ensure!(
        !candidate.is_absolute()
            && !candidate
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir)),
        "enhancement pack path must stay inside the enhancements directory: {rel}"
    );
    Ok(root.join(candidate))
}

impl EnhancementStore {
    pub fn load(dir: impl AsRef<Path>) -> Result<Self> {
        let root = dir.as_ref().to_path_buf();
        let index_path = root.join("index.json");
        let index_bytes = fs::read(&index_path).with_context(|| {
            format!("failed to read enhancement index {}", index_path.display())
        })?;
        let index: EnhancementIndex = serde_json::from_slice(&index_bytes).with_context(|| {
            format!("failed to parse enhancement index {}", index_path.display())
        })?;
        ensure!(
            index.schema == 1,
            "unsupported enhancement index schema {}",
            index.schema
        );

        let mut packs = HashMap::with_capacity(index.packs.len());
        for entry in index.packs {
            let manifest_path = safe_relative(&root, &entry.manifest)?;
            let manifest_bytes = fs::read(&manifest_path)
                .with_context(|| format!("failed to read manifest {}", manifest_path.display()))?;
            let actual_manifest_sha = sha256_text_hex(&manifest_bytes);
            ensure!(
                actual_manifest_sha == entry.manifest_sha256,
                "SHA-256 mismatch for {}: expected {}, got {}",
                entry.manifest,
                entry.manifest_sha256,
                actual_manifest_sha
            );

            let manifest: EnhancementManifest = serde_json::from_slice(&manifest_bytes)
                .with_context(|| format!("failed to parse manifest {}", manifest_path.display()))?;
            ensure!(
                manifest.schema == 1 && manifest.model_id == entry.model_id,
                "invalid enhancement manifest for {}",
                entry.model_id
            );

            let enhancer_path = safe_relative(&root, &entry.prompt_enhancer)?;
            let enhancer_bytes = fs::read(&enhancer_path).with_context(|| {
                format!("failed to read prompt enhancer {}", enhancer_path.display())
            })?;
            let actual_enhancer_sha = sha256_text_hex(&enhancer_bytes);
            ensure!(
                actual_enhancer_sha == entry.prompt_enhancer_sha256
                    && actual_enhancer_sha == manifest.prompt_enhancer.sha256,
                "SHA-256 mismatch for {}: expected {}, got {}",
                entry.prompt_enhancer,
                entry.prompt_enhancer_sha256,
                actual_enhancer_sha
            );
            let prompt_enhancer_text = String::from_utf8(enhancer_bytes).with_context(|| {
                format!("prompt enhancer is not UTF-8: {}", enhancer_path.display())
            })?;

            packs.insert(
                entry.model_id,
                EnhancementPack {
                    manifest,
                    prompt_enhancer_text,
                },
            );
        }

        Ok(Self {
            root,
            reviewed: index.reviewed,
            packs,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn reviewed(&self) -> &str {
        &self.reviewed
    }

    pub fn len(&self) -> usize {
        self.packs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.packs.is_empty()
    }

    pub fn get(&self, model_id: &str) -> Option<&EnhancementPack> {
        self.packs.get(model_id)
    }

    /// Apply verified sampling defaults (without overriding caller-provided values)
    /// and optionally inject the model's `prompt_enhancer.md` into Chat Completions
    /// or Responses payloads.
    pub fn apply_request(&self, path: &str, body: Vec<u8>, inject_prompt: bool) -> Vec<u8> {
        if !matches!(path, "/v1/chat/completions" | "/v1/responses") {
            return body;
        }
        let Ok(mut payload) = serde_json::from_slice::<serde_json::Value>(&body) else {
            return body;
        };
        let Some(obj) = payload.as_object_mut() else {
            return body;
        };
        let Some(model_id) = obj.get("model").and_then(|v| v.as_str()) else {
            return body;
        };
        let Some(pack) = self.packs.get(model_id) else {
            return body;
        };

        let mut modified = false;
        let defaults = &pack.manifest.sampling_defaults;
        if let Some(temp) = defaults.temperature
            && !obj.contains_key("temperature")
        {
            obj.insert("temperature".into(), serde_json::json!(temp));
            modified = true;
        }
        if let Some(top_p) = defaults.top_p
            && !obj.contains_key("top_p")
        {
            obj.insert("top_p".into(), serde_json::json!(top_p));
            modified = true;
        }
        if let Some(top_k) = defaults.top_k
            && !obj.contains_key("top_k")
        {
            obj.insert("top_k".into(), serde_json::json!(top_k));
            modified = true;
        }
        if let Some(pp) = defaults.presence_penalty
            && !obj.contains_key("presence_penalty")
        {
            obj.insert("presence_penalty".into(), serde_json::json!(pp));
            modified = true;
        }

        let should_inject = (inject_prompt || pack.manifest.prompt_enhancer.enabled_by_default)
            && !pack.prompt_enhancer_text.trim().is_empty();
        if should_inject {
            let enhancer = pack.prompt_enhancer_text.trim();
            if path == "/v1/chat/completions" {
                if let Some(messages) = obj.get_mut("messages").and_then(|v| v.as_array_mut()) {
                    if let Some(sys) = messages
                        .iter_mut()
                        .find(|m| m.get("role").and_then(|r| r.as_str()) == Some("system"))
                        && let Some(content) = sys.get_mut("content").and_then(|c| c.as_str())
                    {
                        let merged = format!("{content}\n\n{enhancer}");
                        sys["content"] = serde_json::Value::String(merged);
                        modified = true;
                    } else {
                        messages.insert(
                            0,
                            serde_json::json!({"role": "system", "content": enhancer}),
                        );
                        modified = true;
                    }
                }
            } else if path == "/v1/responses" {
                let merged = match obj.get("instructions").and_then(|v| v.as_str()) {
                    Some(existing) if !existing.trim().is_empty() => {
                        format!("{existing}\n\n{enhancer}")
                    }
                    _ => enhancer.to_owned(),
                };
                obj.insert("instructions".into(), serde_json::Value::String(merged));
                modified = true;
            }
        }

        if !modified {
            return body;
        }
        serde_json::to_vec(&payload).unwrap_or(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("k-lani-link-enh-{name}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn loads_bundled_verified_packs_and_verifies_sha256() {
        let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("deploy/managed/enhancements");
        let store = EnhancementStore::load(&bundled).expect("bundled packs must verify cleanly");
        assert!(!store.is_empty());
        let qwen = store
            .get("qwen4-dflash2")
            .expect("qwen4-dflash2 pack should be present");
        assert_eq!(qwen.manifest.sampling_defaults.presence_penalty, Some(0.0));
        assert_eq!(qwen.manifest.sampling_defaults.temperature, Some(0.6));
        assert!(qwen.prompt_enhancer_text.contains("QWEN4-SAMPLING-PP0"));
    }

    #[test]
    fn rejects_tampered_prompt_enhancer_sha256() {
        let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("deploy/managed/enhancements");
        let tmp = temp_dir("tamper");
        fs::copy(bundled.join("index.json"), tmp.join("index.json")).unwrap();
        let index: EnhancementIndex =
            serde_json::from_slice(&fs::read(tmp.join("index.json")).unwrap()).unwrap();
        for entry in &index.packs {
            let src_m = bundled.join(&entry.manifest);
            let dst_m = tmp.join(&entry.manifest);
            fs::create_dir_all(dst_m.parent().unwrap()).unwrap();
            fs::copy(src_m, dst_m).unwrap();
            let src_e = bundled.join(&entry.prompt_enhancer);
            let dst_e = tmp.join(&entry.prompt_enhancer);
            fs::copy(src_e, dst_e).unwrap();
        }
        let first = &index.packs[0];
        fs::write(tmp.join(&first.prompt_enhancer), "tampered content").unwrap();
        let err = EnhancementStore::load(&tmp).unwrap_err();
        assert!(err.to_string().contains("SHA-256 mismatch"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn applies_defaults_without_overriding_caller_and_injects_prompt_when_enabled() {
        let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("deploy/managed/enhancements");
        let store = EnhancementStore::load(&bundled).unwrap();

        let body = serde_json::to_vec(&serde_json::json!({
            "model": "qwen4-dflash2",
            "temperature": 0.2,
            "messages": [{"role": "user", "content": "Hello"}]
        }))
        .unwrap();

        let out = store.apply_request("/v1/chat/completions", body.clone(), false);
        let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(parsed["temperature"], 0.2);
        assert_eq!(parsed["presence_penalty"], 0.0);
        assert_eq!(parsed["messages"].as_array().unwrap().len(), 1);

        let out_injected = store.apply_request("/v1/chat/completions", body, true);
        let parsed_inj: serde_json::Value = serde_json::from_slice(&out_injected).unwrap();
        let msgs = parsed_inj["messages"].as_array().unwrap();
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0]["role"], "system");
        assert!(
            msgs[0]["content"]
                .as_str()
                .unwrap()
                .contains("Prompt Enhancer:")
        );
    }
}
