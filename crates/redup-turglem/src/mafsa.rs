//! Read-only MAFSA automaton.
//!
//! The MAFSA binary format stores a deterministic acyclic word automaton as
//! two little-endian `u32` arrays: node descriptors and links. A node
//! descriptor has bit 31 set when a key ends at the node and bits 0..30 hold
//! the offset of the node's first link. A link stores an edge label in the top
//! byte, the target node index in the low 24 bits, and is terminated by
//! `0xFF00_0000`.

use std::path::Path;

use crate::error::TurglemError;

const FINAL_BIT: u32 = 0x8000_0000;
const CHILDREN_START_MASK: u32 = 0x7FFF_FFFF;
const LINK_TERMINATOR: u32 = 0xFF00_0000;
const LINK_LABEL_SHIFT: u32 = 24;
const LINK_TARGET_MASK: u32 = 0x00FF_FFFF;
const RESERVED_LABEL: u8 = 0xFF;

/// A loaded MAFSA automaton (the `*.auto` dictionary format).
#[derive(Debug, Clone)]
pub struct Automaton {
    nodes: Vec<u32>,
    links: Vec<u32>,
}

/// Reusable traversal buffers for integer enumeration.
#[derive(Debug, Clone, Default)]
pub(crate) struct WalkScratch {
    path: Vec<u8>,
    frames: Vec<(u32, usize)>,
}

impl WalkScratch {
    pub(crate) fn with_capacity(path: usize, frames: usize) -> Self {
        Self {
            path: Vec::with_capacity(path),
            frames: Vec::with_capacity(frames),
        }
    }
}

impl Automaton {
    /// Parses an automaton from bytes of a MAFSA file.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TurglemError> {
        if bytes.len() < 8 {
            return Err(TurglemError::format("automaton", "truncated header"));
        }
        let nodes_count = read_u32(bytes, 0) as usize;
        let links_count = read_u32(bytes, 4) as usize;
        let words = nodes_count
            .checked_add(links_count)
            .ok_or_else(|| TurglemError::format("automaton", "size overflow"))?;
        let need = words
            .checked_mul(4)
            .and_then(|body| body.checked_add(8))
            .ok_or_else(|| TurglemError::format("automaton", "size overflow"))?;
        if bytes.len() < need {
            return Err(TurglemError::format("automaton", "truncated body"));
        }
        if nodes_count == 0 {
            return Err(TurglemError::format("automaton", "no nodes"));
        }

        let mut nodes = Vec::with_capacity(nodes_count);
        for chunk in bytes[8..8 + nodes_count * 4].as_chunks::<4>().0 {
            nodes.push(u32::from_le_bytes(*chunk));
        }
        let links_start = 8 + nodes_count * 4;
        let mut links = Vec::with_capacity(links_count);
        for chunk in bytes[links_start..need].as_chunks::<4>().0 {
            links.push(u32::from_le_bytes(*chunk));
        }

        let automaton = Self { nodes, links };
        automaton.validate()?;
        Ok(automaton)
    }

    /// Loads an automaton from a file.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, TurglemError> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).map_err(|source| TurglemError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_bytes(&bytes)
    }

    /// Checks whether the exact letter sequence is a key in the automaton.
    pub fn contains(&self, letters: &[u8]) -> bool {
        if letters.is_empty() {
            return false;
        }
        let mut current = self.nodes[0];
        for &label in letters {
            match self.delta(current, label) {
                Some(target) => current = self.nodes[target],
                None => return false,
            }
        }
        is_final(current)
    }

    /// Finds the first prefix of `letters` that is a key in the automaton.
    ///
    /// Tries every start position of `letters` and returns the start position
    /// and the matched slice of the first successful match.
    pub fn search<'a>(&self, letters: &'a [u8]) -> Option<(usize, &'a [u8])> {
        for cur_pos in 0..letters.len() {
            let mut i = cur_pos;
            let mut current = self.nodes[0];
            while i < letters.len() && !is_final(current) {
                let label = letters[i];
                i += 1;
                match self.delta(current, label) {
                    Some(target) => current = self.nodes[target],
                    None => break,
                }
            }
            if is_final(current) {
                return Some((cur_pos, &letters[cur_pos..i]));
            }
        }
        None
    }

    /// Enumerates integer pairs stored after `delimiter` for the key `letters`.
    ///
    /// Each key in the dictionary is followed by `delimiter`, a base-`delimiter`
    /// encoding of an integer, another `delimiter`, and a second integer.
    pub fn enumerate_int_pair(&self, letters: &[u8], delimiter: u8) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        self.enumerate_int_pair_into(letters, delimiter, None, &mut out);
        out
    }

    /// Enumerates integers stored after `delimiter` for the key `letters`.
    pub fn enumerate_int(&self, letters: &[u8], delimiter: u8) -> Vec<i32> {
        let mut out = Vec::new();
        self.enumerate_int_into(letters, delimiter, None, &mut out);
        out
    }

    pub(crate) fn enumerate_int_pair_into(
        &self,
        letters: &[u8],
        delimiter: u8,
        limit: Option<usize>,
        out: &mut Vec<(i32, i32)>,
    ) -> usize {
        let mut walk = WalkScratch::default();
        self.enumerate_int_pair_into_with(letters, delimiter, limit, out, &mut walk)
    }

    pub(crate) fn enumerate_int_pair_into_with(
        &self,
        letters: &[u8],
        delimiter: u8,
        limit: Option<usize>,
        out: &mut Vec<(i32, i32)>,
        walk: &mut WalkScratch,
    ) -> usize {
        let before = out.len();
        let Some(node_data) = self.follow_node_data(letters) else {
            return 0;
        };
        let Some(child) = self.delta(node_data, delimiter) else {
            return 0;
        };
        self.walk_ints(child, walk, |path| {
            if let Some(pair) = val_to_int_pair(path, delimiter) {
                if limit.is_none_or(|limit| out.len() - before < limit) {
                    out.push(pair);
                }
                if limit.is_some_and(|limit| out.len() - before >= limit) {
                    return true;
                }
            }
            false
        });
        out.len() - before
    }

    pub(crate) fn enumerate_int_into(
        &self,
        letters: &[u8],
        delimiter: u8,
        limit: Option<usize>,
        out: &mut Vec<i32>,
    ) -> usize {
        let before = out.len();
        let Some(node_data) = self.follow_node_data(letters) else {
            return 0;
        };
        let Some(child) = self.delta(node_data, delimiter) else {
            return 0;
        };
        let mut walk = WalkScratch::default();
        self.walk_ints(child, &mut walk, |path| {
            if limit.is_none_or(|limit| out.len() - before < limit) {
                out.push(val_to_int(path, delimiter));
            }
            limit.is_some_and(|limit| out.len() - before >= limit)
        });
        out.len() - before
    }

    /// Walks the subtree below `node_index` in link order and calls `emit`
    /// with the edge-label path at every final node. Stops early when `emit`
    /// returns `true`.
    fn walk_ints(
        &self,
        node_index: usize,
        walk: &mut WalkScratch,
        mut emit: impl FnMut(&[u8]) -> bool,
    ) {
        walk.path.clear();
        walk.frames.clear();
        let root = self.nodes[node_index];
        if is_final(root) && emit(&walk.path) {
            return;
        }
        walk.frames.push((root, children_start(root) as usize));

        while !walk.frames.is_empty() {
            let last = walk.frames.len() - 1;
            let (_, link_idx) = walk.frames[last];
            let link = self.links[link_idx];
            if link == LINK_TERMINATOR {
                walk.frames.pop();
                if !walk.frames.is_empty() {
                    walk.path.pop();
                }
                continue;
            }
            walk.frames[last].1 = link_idx + 1;
            let label = (link >> LINK_LABEL_SHIFT) as u8;
            let target = (link & LINK_TARGET_MASK) as usize;
            walk.path.push(label);
            let child_data = self.nodes[target];
            if is_final(child_data) && emit(&walk.path) {
                return;
            }
            walk.frames
                .push((child_data, children_start(child_data) as usize));
        }
    }

    fn follow_node_data(&self, letters: &[u8]) -> Option<u32> {
        let mut current = self.nodes[0];
        for &label in letters {
            let target = self.delta(current, label)?;
            current = self.nodes[target];
        }
        Some(current)
    }

    fn delta(&self, node_data: u32, label: u8) -> Option<usize> {
        let mut idx = children_start(node_data) as usize;
        loop {
            let link = *self.links.get(idx)?;
            if link == LINK_TERMINATOR {
                return None;
            }
            if (link >> LINK_LABEL_SHIFT) as u8 == label {
                let target = (link & LINK_TARGET_MASK) as usize;
                return if target == 0 { None } else { Some(target) };
            }
            idx += 1;
        }
    }

    fn validate(&self) -> Result<(), TurglemError> {
        let nodes_len = self.nodes.len();
        let links_len = self.links.len();
        let mut starts = Vec::with_capacity(nodes_len);

        for (i, &node) in self.nodes.iter().enumerate() {
            let start = children_start(node) as usize;
            if start >= links_len {
                return Err(TurglemError::format(
                    "automaton",
                    format!("node {i} points past the link array"),
                ));
            }
            starts.push(start);
            let mut idx = start;
            loop {
                let Some(&link) = self.links.get(idx) else {
                    return Err(TurglemError::format(
                        "automaton",
                        format!("node {i} has an unterminated link list"),
                    ));
                };
                if link == LINK_TERMINATOR {
                    break;
                }
                let label = (link >> LINK_LABEL_SHIFT) as u8;
                if label == RESERVED_LABEL {
                    return Err(TurglemError::format(
                        "automaton",
                        format!("node {i} uses reserved label 0xFF"),
                    ));
                }
                let target = (link & LINK_TARGET_MASK) as usize;
                if target == 0 || target >= nodes_len {
                    return Err(TurglemError::format(
                        "automaton",
                        format!("node {i} links to invalid node {target}"),
                    ));
                }
                idx += 1;
            }
        }

        // Reject cycles so that lookups and traversal always terminate.
        let mut color = vec![0u8; nodes_len];
        let mut stack: Vec<(usize, usize)> = Vec::new();
        for start_node in 0..nodes_len {
            if color[start_node] != 0 {
                continue;
            }
            color[start_node] = 1;
            stack.push((start_node, starts[start_node]));
            while !stack.is_empty() {
                let last = stack.len() - 1;
                let (node, link_idx) = stack[last];
                let link = self.links[link_idx];
                if link == LINK_TERMINATOR {
                    color[node] = 2;
                    stack.pop();
                    continue;
                }
                stack[last].1 = link_idx + 1;
                let target = (link & LINK_TARGET_MASK) as usize;
                match color[target] {
                    0 => {
                        color[target] = 1;
                        stack.push((target, starts[target]));
                    }
                    1 => {
                        return Err(TurglemError::format("automaton", "cycle detected"));
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

fn is_final(node_data: u32) -> bool {
    (node_data & FINAL_BIT) != 0
}

fn children_start(node_data: u32) -> u32 {
    node_data & CHILDREN_START_MASK
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn val_to_int(letters: &[u8], delimiter: u8) -> i32 {
    let mut count = 0i32;
    for &letter in letters.iter().rev() {
        count = count
            .wrapping_mul(i32::from(delimiter))
            .wrapping_add(i32::from(letter));
    }
    count
}

fn val_to_int_pair(letters: &[u8], delimiter: u8) -> Option<(i32, i32)> {
    let mut count = 0i32;
    let mut i = letters.len();
    let mut found = false;
    while i > 0 {
        i -= 1;
        if letters[i] == delimiter {
            found = true;
            break;
        }
        count = count
            .wrapping_mul(i32::from(delimiter))
            .wrapping_add(i32::from(letters[i]));
    }
    if !found {
        return None;
    }
    let second = count;
    count = 0;
    while i > 0 {
        i -= 1;
        count = count
            .wrapping_mul(i32::from(delimiter))
            .wrapping_add(i32::from(letters[i]));
    }
    Some((count, second))
}
