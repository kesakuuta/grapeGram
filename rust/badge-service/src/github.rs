use std::env;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::{json, Value};

use crate::error::{internal, ApiError};

pub fn publish_if_configured(data_dir: &std::path::Path, files: &[&str]) -> Result<(), ApiError> {
    let repo = match env::var("GRP_GITHUB_REPO") {
        Ok(value) if !value.trim().is_empty() => value.trim().to_string(),
        _ => return Ok(()),
    };
    if !valid_repo(&repo) {
        return Err(internal("invalid GRP_GITHUB_REPO"));
    }
    let branch = env::var("GRP_GITHUB_BRANCH").unwrap_or_else(|_| "main".to_string());
    if branch.is_empty() || branch.starts_with('-') || branch.contains("..") {
        return Err(internal("invalid GRP_GITHUB_BRANCH"));
    }

    // Create both blobs and publish them in one Git tree/commit. Separate
    // Contents API updates briefly expose a JSON file with the old signature.
    let ref_endpoint = format!("repos/{repo}/git/ref/heads/{branch}");
    let reference = gh_api(&ref_endpoint, "GET", None)?;
    let parent = reference["object"]["sha"]
        .as_str()
        .ok_or_else(|| internal("GitHub ref response has no commit SHA"))?;
    let commit_endpoint = format!("repos/{repo}/git/commits/{parent}");
    let parent_commit = gh_api(&commit_endpoint, "GET", None)?;
    let base_tree = parent_commit["tree"]["sha"]
        .as_str()
        .ok_or_else(|| internal("GitHub commit response has no tree SHA"))?;

    let mut tree_entries = Vec::with_capacity(files.len());
    for name in files {
        if name.starts_with('/') || name.split('/').any(|part| part.is_empty() || part == "..") {
            return Err(internal("invalid badge publication path"));
        }
        let bytes = fs::read(data_dir.join(name))?;
        let blob = gh_api(
            &format!("repos/{repo}/git/blobs"),
            "POST",
            Some(&json!({
                "content": STANDARD.encode(bytes),
                "encoding": "base64"
            })),
        )?;
        let blob_sha = blob["sha"]
            .as_str()
            .ok_or_else(|| internal("GitHub blob response has no SHA"))?;
        tree_entries.push(json!({
            "path": format!("data/{name}"),
            "mode": "100644",
            "type": "blob",
            "sha": blob_sha
        }));
    }

    let tree = gh_api(
        &format!("repos/{repo}/git/trees"),
        "POST",
        Some(&json!({
            "base_tree": base_tree,
            "tree": tree_entries
        })),
    )?;
    let tree_sha = tree["sha"]
        .as_str()
        .ok_or_else(|| internal("GitHub tree response has no SHA"))?;
    let new_commit = gh_api(
        &format!("repos/{repo}/git/commits"),
        "POST",
        Some(&json!({
            "message": "chore(badges): publish signed badge data",
            "tree": tree_sha,
            "parents": [parent]
        })),
    )?;
    let new_sha = new_commit["sha"]
        .as_str()
        .ok_or_else(|| internal("GitHub commit response has no SHA"))?;
    gh_api(
        &format!("repos/{repo}/git/refs/heads/{branch}"),
        "PATCH",
        Some(&json!({"sha": new_sha, "force": false})),
    )?;
    Ok(())
}

fn valid_repo(repo: &str) -> bool {
    let mut parts = repo.split('/');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(owner), Some(name), None) => {
            !owner.is_empty()
                && !name.is_empty()
                && owner.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
        }
        _ => false,
    }
}

fn gh_api(endpoint: &str, method: &str, body: Option<&Value>) -> Result<Value, ApiError> {
    let mut command = Command::new("gh");
    command
        .arg("api")
        .arg(endpoint)
        .arg("--method")
        .arg(method)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if body.is_some() {
        command.arg("--input").arg("-");
        command.stdin(Stdio::piped());
    }

    let token = env::var("GRP_GITHUB_TOKEN")
        .or_else(|_| env::var("GH_TOKEN"))
        .map_err(|_| internal("GRP_GITHUB_TOKEN or GH_TOKEN is required"))?;
    command.env("GH_TOKEN", token);

    let mut child = command.spawn()?;
    if let Some(value) = body {
        let bytes = serde_json::to_vec(value)?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(&bytes)?;
        }
    }
    let output = child.wait_with_output()?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(internal(format!("GitHub API request failed: {}", detail.trim())));
    }
    if output.stdout.is_empty() {
        return Ok(Value::Null);
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_repository_names() {
        assert!(valid_repo("kesakuuta/grapeGram"));
        assert!(valid_repo("owner/repo.name"));
        assert!(!valid_repo("owner"));
        assert!(!valid_repo("owner/repo/extra"));
        assert!(!valid_repo("../owner/repo"));
        assert!(!valid_repo("owner/repo?x=1"));
    }
}
