// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Closure module graph parsing and script request matching for front-end snapshots.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Maximum length of one Closure module name.
const MAX_MODULE_NAME_LEN: usize = 128;

/// Byte range of one module script inside the packed module archive.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub(crate) struct ModuleSpan {
    /// Starting byte offset inside the archive file.
    pub(crate) offset: u64,
    /// Byte length of the module script.
    pub(crate) len: u64,
}

/// JSON shape returned by Closure module metadata requests.
#[derive(Deserialize)]
struct ModuleGraphPayload {
    /// Slash-delimited module graph with base-36 dependency indices.
    #[serde(rename = "moduleGraph")]
    module_graph: String,
}

/// One node in the Closure module dependency graph.
#[derive(Debug)]
struct ModuleNode {
    /// Module name.
    name: String,
    /// Indices of direct dependency nodes.
    deps: Vec<usize>,
}

/// Parsed Closure module graph for one Flow front-end build.
#[derive(Debug)]
pub(crate) struct ModuleGraph {
    /// All module nodes in graph order.
    nodes: Vec<ModuleNode>,
    /// Lookup map from module name to index in `nodes`.
    by_name: HashMap<String, usize>,
}

/// Parsed parameters of a lazy Closure script request.
#[derive(Debug)]
pub(crate) struct LazyRequest {
    /// Requested module names from the `m=` URL segment.
    pub(crate) modules: Vec<String>,
    /// True when the request includes transitive dependencies (`d=1`).
    pub(crate) include_deps: bool,
    /// Already loaded module names from `exm=` and `excm=`.
    pub(crate) excluded: Vec<String>,
    /// Extra dependency edges from the `ee=` URL segment.
    pub(crate) extra_edges: Vec<(String, Vec<String>)>,
}

/// Kind of Closure script request that a front-end snapshot can answer.
#[derive(Debug)]
pub(crate) enum ScriptRequest {
    /// Request for the base `_b` script.
    Base,
    /// Request for the `md=1` module graph JSON metadata.
    Metadata,
    /// Request for one or more lazy modules.
    Lazy(LazyRequest),
}

impl ModuleGraph {
    /// Parses a `md=1` metadata JSON document into a validated module graph.
    pub(crate) fn parse_json(json_text: &str) -> Result<Self> {
        let payload: ModuleGraphPayload = serde_json::from_str(json_text)
            .context("Failed to parse the Flow module graph JSON")?;
        let mut nodes = Vec::new();
        let mut by_name = HashMap::new();
        for entry in payload
            .module_graph
            .split('/')
            .filter(|part| !part.is_empty())
        {
            let (name, dep_text) = match entry.split_once(':') {
                Some((head, tail)) => (head, tail),
                None => (entry, ""),
            };
            anyhow::ensure!(
                is_valid_module_name(name),
                "Invalid module name in Flow module graph"
            );
            let mut deps = Vec::new();
            for token in dep_text.split(',').filter(|part| !part.is_empty()) {
                let index = usize::from_str_radix(token, 36)
                    .context("Invalid dependency index in Flow module graph")?;
                deps.push(index);
            }
            let index = nodes.len();
            anyhow::ensure!(
                by_name.insert(name.to_string(), index).is_none(),
                "Duplicate module name in Flow module graph"
            );
            nodes.push(ModuleNode {
                name: name.to_string(),
                deps,
            });
        }
        anyhow::ensure!(!nodes.is_empty(), "The Flow module graph is empty");
        for node in &nodes {
            for &dep in &node.deps {
                anyhow::ensure!(
                    dep < nodes.len(),
                    "Dependency index out of range in Flow module graph"
                );
            }
        }
        Ok(Self { nodes, by_name })
    }

    /// Returns all module names except `_b` in graph order.
    pub(crate) fn non_base_names(&self) -> Vec<String> {
        self.nodes
            .iter()
            .filter(|node| node.name != "_b")
            .map(|node| node.name.clone())
            .collect()
    }

    /// Expands requested modules into the ordered module list to serve.
    ///
    /// Returns `None` when any requested module does not exist in this graph.
    pub(crate) fn expand(&self, request: &LazyRequest) -> Option<Vec<String>> {
        let extra = self.index_extra_edges(&request.extra_edges);
        let mut excluded = vec![false; self.nodes.len()];
        if let Some(&base_idx) = self.by_name.get("_b") {
            excluded[base_idx] = true;
        }
        for name in &request.excluded {
            if let Some(&idx) = self.by_name.get(name) {
                self.mark_reachable(idx, request.include_deps, &extra, &mut excluded);
            }
        }

        let mut needed = vec![false; self.nodes.len()];
        for name in &request.modules {
            if name == "_b" {
                continue;
            }
            let &idx = self.by_name.get(name)?;
            self.collect_needed(idx, request.include_deps, &extra, &excluded, &mut needed);
        }

        let ordered = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(idx, _)| needed[*idx])
            .map(|(_, node)| node.name.clone())
            .collect();
        Some(ordered)
    }

    /// Converts named `ee=` edges into node index lists.
    fn index_extra_edges(
        &self,
        extra_edges: &[(String, Vec<String>)],
    ) -> HashMap<usize, Vec<usize>> {
        let mut indexed: HashMap<usize, Vec<usize>> = HashMap::new();
        for (source, targets) in extra_edges {
            let Some(&src_idx) = self.by_name.get(source) else {
                continue;
            };
            let entry = indexed.entry(src_idx).or_default();
            for target in targets {
                if let Some(&dst_idx) = self.by_name.get(target) {
                    entry.push(dst_idx);
                }
            }
        }
        indexed
    }

    /// Marks `start` and optionally all transitive dependencies in `mask`.
    fn mark_reachable(
        &self,
        start: usize,
        include_deps: bool,
        extra: &HashMap<usize, Vec<usize>>,
        mask: &mut [bool],
    ) {
        let mut stack = vec![start];
        while let Some(idx) = stack.pop() {
            if mask[idx] {
                continue;
            }
            mask[idx] = true;
            if include_deps {
                stack.extend(self.nodes[idx].deps.iter().copied());
                if let Some(more) = extra.get(&idx) {
                    stack.extend(more.iter().copied());
                }
            }
        }
    }

    /// Marks `start` and optionally all non-excluded dependencies in `needed`.
    fn collect_needed(
        &self,
        start: usize,
        include_deps: bool,
        extra: &HashMap<usize, Vec<usize>>,
        excluded: &[bool],
        needed: &mut [bool],
    ) {
        let mut stack = vec![start];
        while let Some(idx) = stack.pop() {
            if excluded[idx] || needed[idx] {
                continue;
            }
            needed[idx] = true;
            if include_deps {
                stack.extend(self.nodes[idx].deps.iter().copied());
                if let Some(more) = extra.get(&idx) {
                    stack.extend(more.iter().copied());
                }
            }
        }
    }
}

/// Returns true when `name` is a valid Closure module identifier.
fn is_valid_module_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_MODULE_NAME_LEN
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'*'))
}

/// Parses an `ee=` URL segment into `(module, extra_dependencies)` pairs.
fn parse_extra_edges(value: &str) -> Vec<(String, Vec<String>)> {
    value
        .split(';')
        .filter_map(|item| {
            let (source, targets) = item.split_once(':')?;
            if source.is_empty() {
                return None;
            }
            let deps: Vec<String> = targets
                .split(',')
                .filter(|name| !name.is_empty())
                .map(ToString::to_string)
                .collect();
            (!deps.is_empty()).then(|| (source.to_string(), deps))
        })
        .collect()
}

/// Classifies a Flow script request URL for a pinned build.
pub(crate) fn parse_script_request(
    url: &str,
    base_url: &str,
    key_segment: &str,
    script_url_prefix: &str,
) -> Option<ScriptRequest> {
    if url == base_url {
        return Some(ScriptRequest::Base);
    }
    let clean = url.split(['?', '#']).next().unwrap_or(url);
    let rest = clean.strip_prefix(script_url_prefix)?;
    let segments: Vec<&str> = rest.split('/').filter(|part| !part.is_empty()).collect();
    if !segments.contains(&key_segment) {
        return None;
    }
    if segments.iter().any(|segment| {
        segment
            .strip_prefix("md=")
            .is_some_and(|value| !value.is_empty() && value != "0")
    }) {
        return Some(ScriptRequest::Metadata);
    }
    let modules_value = segments
        .iter()
        .rev()
        .find_map(|segment| segment.strip_prefix("m="))?;
    let modules: Vec<String> = modules_value
        .split(',')
        .filter(|name| !name.is_empty())
        .map(ToString::to_string)
        .collect();
    if modules.is_empty() {
        return None;
    }
    if modules.len() == 1 && modules[0] == "_b" {
        return Some(ScriptRequest::Base);
    }
    let include_deps = segments.contains(&"d=1");
    let mut excluded = Vec::new();
    let mut extra_edges = Vec::new();
    for segment in &segments {
        if let Some(list) = segment
            .strip_prefix("exm=")
            .or_else(|| segment.strip_prefix("excm="))
        {
            excluded.extend(
                list.split(',')
                    .filter(|name| !name.is_empty())
                    .map(ToString::to_string),
            );
        } else if let Some(edges) = segment.strip_prefix("ee=") {
            extra_edges.extend(parse_extra_edges(edges));
        }
    }
    Some(ScriptRequest::Lazy(LazyRequest {
        modules,
        include_deps,
        excluded,
        extra_edges,
    }))
}
