//! Minimal deterministic acyclic automaton (MAFSA) builder.
//!
//! The builder accepts an arbitrary list of keys, sorts and deduplicates it,
//! and incrementally minimizes the automaton while walking the sorted keys
//! (the standard Daciuk construction). The serialized layout matches the
//! MAFSA binary format read by `redup-turglem`: a root node at index 0,
//! followed by canonical states with children stored in ascending label
//! order.

use crate::error::CompileError;
use crate::fastmap::FastMap;

const FINAL_BIT: u32 = 0x8000_0000;
const LINK_TERMINATOR: u32 = 0xFF00_0000;
const MAX_TARGET_INDEX: usize = 0x00FF_FFFF;
const MAX_CHILDREN_START: usize = 0x7FFF_FFFF;
const MAX_LABEL: usize = 0xFE;

/// Children of a mutable spine node, sorted by label.
///
/// Four inline slots avoid heap allocations for the vast majority of trie
/// nodes; wider nodes spill into a vector.
#[derive(Default)]
struct Children {
    inline: [(u8, u32); 4],
    len: u8,
    extra: Vec<(u8, u32)>,
}

impl Children {
    fn as_slice(&self) -> &[(u8, u32)] {
        if self.extra.is_empty() {
            &self.inline[..usize::from(self.len)]
        } else {
            &self.extra
        }
    }

    fn insert(&mut self, label: u8, target: u32) {
        if self.extra.is_empty() {
            let len = usize::from(self.len);
            match self.inline[..len].binary_search_by_key(&label, |&(l, _)| l) {
                Ok(pos) => self.inline[pos].1 = target,
                Err(pos) if len < self.inline.len() => {
                    self.inline.copy_within(pos..len, pos + 1);
                    self.inline[pos] = (label, target);
                    self.len += 1;
                }
                Err(pos) => {
                    let mut extra: Vec<(u8, u32)> = self.inline[..len].to_vec();
                    extra.insert(pos, (label, target));
                    self.extra = extra;
                }
            }
        } else {
            match self.extra.binary_search_by_key(&label, |&(l, _)| l) {
                Ok(pos) => self.extra[pos].1 = target,
                Err(pos) => self.extra.insert(pos, (label, target)),
            }
        }
    }
}

#[derive(Default)]
struct MutableNode {
    final_: bool,
    children: Children,
}

struct CanonicalNode {
    final_: bool,
    start: u32,
    len: u16,
    next: u32,
    hash: u64,
}

const NONE: u32 = u32::MAX;

struct Registry {
    nodes: Vec<CanonicalNode>,
    arena: Vec<(u8, u32)>,
    table: FastMap<u64, u32>,
}

impl Registry {
    fn new() -> Self {
        Self {
            nodes: Vec::new(),
            arena: Vec::new(),
            table: FastMap::default(),
        }
    }

    fn register(&mut self, final_: bool, children: &[(u8, u32)]) -> Result<u32, CompileError> {
        let hash = node_hash(final_, children);
        let mut id = self.table.get(&hash).copied().unwrap_or(NONE);
        while id != NONE {
            let node = &self.nodes[id as usize];
            let start = node.start as usize;
            let len = usize::from(node.len);
            if node.final_ == final_
                && node.hash == hash
                && self.arena[start..start + len] == *children
            {
                return Ok(id);
            }
            id = node.next;
        }

        if self.nodes.len() >= MAX_TARGET_INDEX {
            return Err(CompileError::TooLarge {
                what: "automaton nodes",
                value: self.nodes.len() + 2,
            });
        }
        let len = u16::try_from(children.len()).map_err(|_| CompileError::TooLarge {
            what: "node children",
            value: children.len(),
        })?;
        let start = u32::try_from(self.arena.len()).map_err(|_| CompileError::TooLarge {
            what: "automaton links",
            value: self.arena.len(),
        })?;
        self.arena.extend_from_slice(children);
        let new_id = u32::try_from(self.nodes.len()).map_err(|_| CompileError::TooLarge {
            what: "automaton nodes",
            value: self.nodes.len(),
        })?;
        let head = self.table.get(&hash).copied().unwrap_or(NONE);
        self.nodes.push(CanonicalNode {
            final_,
            start,
            len,
            next: head,
            hash,
        });
        self.table.insert(hash, new_id);
        Ok(new_id)
    }
}

fn node_hash(final_: bool, children: &[(u8, u32)]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut push = |value: u64| {
        hash ^= value;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    };
    push(u64::from(final_));
    push(children.len() as u64);
    for &(label, target) in children {
        push(u64::from(label));
        push(u64::from(target));
    }
    hash
}

/// Builds a MAFSA automaton file from the given keys.
///
/// Keys are sorted and deduplicated internally, so callers may pass them in
/// any order. The result is deterministic for a given key set.
pub(crate) fn build_automaton(mut keys: Vec<Vec<u8>>) -> Result<Vec<u8>, CompileError> {
    keys.sort_unstable();
    keys.dedup();

    let mut registry = Registry::new();
    let mut spine: Vec<MutableNode> = vec![MutableNode::default()];
    let mut prev_key: Vec<u8> = Vec::new();
    for key in keys {
        let common = common_prefix_len(&prev_key, &key);
        close_suffix(&mut spine, &prev_key, common, &mut registry)?;
        for _ in &key[common..] {
            spine.push(MutableNode::default());
        }
        if let Some(last) = spine.last_mut() {
            last.final_ = true;
        }
        prev_key.clear();
        prev_key.extend_from_slice(&key);
    }
    close_suffix(&mut spine, &prev_key, 0, &mut registry)?;
    let Some(root) = spine.pop() else {
        return Err(CompileError::TooLarge {
            what: "automaton root",
            value: 0,
        });
    };
    serialize(&root, &registry)
}

fn common_prefix_len(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

/// Pops nodes above `common` depth, registering them and attaching them to
/// their parents.
fn close_suffix(
    spine: &mut Vec<MutableNode>,
    prev_key: &[u8],
    common: usize,
    registry: &mut Registry,
) -> Result<(), CompileError> {
    while spine.len() - 1 > common {
        let depth = spine.len() - 1;
        let Some(node) = spine.pop() else {
            break;
        };
        let label = prev_key[depth - 1];
        let id = registry.register(node.final_, node.children.as_slice())?;
        if let Some(parent) = spine.last_mut() {
            parent.children.insert(label, id);
        }
    }
    Ok(())
}

fn serialize(root: &MutableNode, registry: &Registry) -> Result<Vec<u8>, CompileError> {
    let node_count = registry
        .nodes
        .len()
        .checked_add(1)
        .ok_or(CompileError::TooLarge {
            what: "automaton nodes",
            value: usize::MAX,
        })?;
    if node_count > MAX_TARGET_INDEX + 1 {
        return Err(CompileError::TooLarge {
            what: "automaton nodes",
            value: node_count,
        });
    }

    let mut nodes: Vec<u32> = Vec::with_capacity(node_count);
    let mut links: Vec<u32> = Vec::new();

    emit_node(
        root.final_,
        root.children.as_slice(),
        &mut nodes,
        &mut links,
    )?;
    for node in &registry.nodes {
        let start = node.start as usize;
        let len = usize::from(node.len);
        emit_node(
            node.final_,
            &registry.arena[start..start + len],
            &mut nodes,
            &mut links,
        )?;
    }

    let links_count = u32::try_from(links.len()).map_err(|_| CompileError::TooLarge {
        what: "automaton links",
        value: links.len(),
    })?;
    let nodes_count = u32::try_from(nodes.len()).map_err(|_| CompileError::TooLarge {
        what: "automaton nodes",
        value: nodes.len(),
    })?;

    let mut out = Vec::with_capacity(8 + (nodes.len() + links.len()) * 4);
    out.extend_from_slice(&nodes_count.to_le_bytes());
    out.extend_from_slice(&links_count.to_le_bytes());
    for node in nodes {
        out.extend_from_slice(&node.to_le_bytes());
    }
    for link in links {
        out.extend_from_slice(&link.to_le_bytes());
    }
    Ok(out)
}

fn emit_node(
    final_: bool,
    children: &[(u8, u32)],
    nodes: &mut Vec<u32>,
    links: &mut Vec<u32>,
) -> Result<(), CompileError> {
    let start = links.len();
    if start > MAX_CHILDREN_START {
        return Err(CompileError::TooLarge {
            what: "automaton links",
            value: start,
        });
    }
    let descriptor = (if final_ { FINAL_BIT } else { 0 }) | start as u32;
    nodes.push(descriptor);
    for &(label, canonical_id) in children {
        let label = usize::from(label);
        if label > MAX_LABEL {
            return Err(CompileError::TooLarge {
                what: "automaton label",
                value: label,
            });
        }
        let target = usize::try_from(canonical_id)
            .ok()
            .and_then(|id| id.checked_add(1))
            .ok_or(CompileError::TooLarge {
                what: "automaton nodes",
                value: canonical_id as usize,
            })?;
        if target > MAX_TARGET_INDEX {
            return Err(CompileError::TooLarge {
                what: "automaton nodes",
                value: target,
            });
        }
        links.push(((label as u32) << 24) | target as u32);
    }
    links.push(LINK_TERMINATOR);
    Ok(())
}
