#![allow(dead_code)]

//! Synthetic DAWG 0.8 file builder used by integration tests.

use std::collections::{BTreeMap, VecDeque};

const IS_LEAF_BIT: u32 = 1 << 31;
const HAS_LEAF_BIT: u32 = 1 << 8;
const MAX_OFFSET: usize = 1 << 21;

#[derive(Default)]
struct Node {
    children: BTreeMap<u8, usize>,
    value: Option<u32>,
}

struct PlacedNode {
    slot: usize,
    offset: usize,
    child_labels: Vec<u8>,
}

/// Builds dictionary files in the DAWG 0.8 binary format from a key/value list.
pub(crate) struct DawgBuilder {
    nodes: Vec<Node>,
}

impl DawgBuilder {
    /// Creates an empty builder (with a root node).
    pub(crate) fn new() -> Self {
        Self {
            nodes: vec![Node::default()],
        }
    }

    /// Inserts a key with a value. Keys must be non-empty and must not contain NUL.
    pub(crate) fn insert(&mut self, key: &[u8], value: u32) -> &mut Self {
        assert!(!key.is_empty(), "empty keys are not used in tests");
        assert!(!key.contains(&0), "keys with NUL bytes are not supported");
        assert!(value < IS_LEAF_BIT, "value must fit in 31 bits");
        let mut node = 0usize;
        for &byte in key {
            let next = match self.nodes[node].children.get(&byte) {
                Some(&next) => next,
                None => {
                    let next = self.nodes.len();
                    self.nodes.push(Node::default());
                    self.nodes[node].children.insert(byte, next);
                    next
                }
            };
            node = next;
        }
        self.nodes[node].value = Some(value);
        self
    }

    /// Inserts a key without a meaningful value.
    pub(crate) fn insert_key(&mut self, key: &[u8]) -> &mut Self {
        self.insert(key, 0)
    }

    /// Serializes the dictionary unit array only (`DAWG` / `IntDAWG` format).
    pub(crate) fn to_units_bytes(&self) -> Vec<u8> {
        let layout = self.layout();
        let mut out = Vec::with_capacity(4 + layout.units.len() * 4);
        out.extend_from_slice(&(layout.units.len() as u32).to_le_bytes());
        for &unit in &layout.units {
            out.extend_from_slice(&unit.to_le_bytes());
        }
        out
    }

    /// Serializes the unit array followed by the guide table.
    pub(crate) fn to_completion_bytes(&self) -> Vec<u8> {
        let layout = self.layout();
        let mut out = self.to_units_bytes();
        let count = layout.units.len();
        out.extend_from_slice(&(count as u32).to_le_bytes());
        let mut guide = vec![0u8; count * 2];
        for (node_id, &slot) in layout.slots.iter().enumerate() {
            let labels: Vec<u8> = self.nodes[node_id].children.keys().copied().collect();
            if let Some(&first) = labels.first() {
                guide[slot * 2] = first;
            }
            for (idx, &label) in labels.iter().enumerate() {
                let child_id = self.nodes[node_id].children[&label];
                let child_slot = layout.slots[child_id];
                if let Some(&next_label) = labels.get(idx + 1) {
                    guide[child_slot * 2 + 1] = next_label;
                }
            }
        }
        out.extend_from_slice(&guide);
        out
    }

    fn layout(&self) -> Layout {
        let mut layout = Layout {
            units: Vec::new(),
            slots: vec![usize::MAX; self.nodes.len()],
            occupied_node: Vec::new(),
            occupied_leaf: Vec::new(),
        };
        layout.ensure(1);
        layout.slots[0] = 0;
        layout.occupied_node[0] = true;

        let mut placed: Vec<PlacedNode> = Vec::new();
        let mut queue: VecDeque<(usize, usize, u8)> = VecDeque::new();
        queue.push_back((0, 0, 0));

        while let Some((node_id, slot, incoming_label)) = queue.pop_front() {
            let node = &self.nodes[node_id];
            let children: Vec<(u8, usize)> = node.children.iter().map(|(&l, &c)| (l, c)).collect();
            let child_labels: Vec<u8> = children.iter().map(|&(l, _)| l).collect();
            let has_leaf = node.value.is_some();
            let mut chosen = None;
            for offset in 1..MAX_OFFSET {
                if layout.offset_fits(slot, offset, has_leaf, &children, &placed) {
                    chosen = Some(offset);
                    break;
                }
            }
            let offset = chosen.expect("dawg builder: could not place node");

            let max_slot = std::iter::once(slot ^ offset)
                .chain(
                    children
                        .iter()
                        .map(|&(l, _)| slot ^ offset ^ usize::from(l)),
                )
                .max()
                .unwrap_or(slot);
            layout.ensure(max_slot + 1);

            if let Some(value) = node.value {
                let value_slot = slot ^ offset;
                layout.units[value_slot] = IS_LEAF_BIT | value;
                layout.occupied_leaf[value_slot] = true;
            }
            for &(label, child_id) in &children {
                let child_slot = slot ^ offset ^ usize::from(label);
                layout.units[child_slot] = u32::from(label);
                layout.occupied_node[child_slot] = true;
                layout.slots[child_id] = child_slot;
                queue.push_back((child_id, child_slot, label));
            }
            layout.units[slot] = ((offset as u32) << 10)
                | if has_leaf { HAS_LEAF_BIT } else { 0 }
                | u32::from(incoming_label);

            placed.push(PlacedNode {
                slot,
                offset,
                child_labels,
            });
        }

        let used = (0..layout.units.len())
            .rev()
            .find(|&i| layout.occupied_node[i] || layout.occupied_leaf[i])
            .map_or(0, |i| i + 1);
        layout.units.truncate(used);
        layout
    }
}

struct Layout {
    units: Vec<u32>,
    slots: Vec<usize>,
    occupied_node: Vec<bool>,
    occupied_leaf: Vec<bool>,
}

impl Layout {
    fn ensure(&mut self, len: usize) {
        if self.units.len() < len {
            self.units.resize(len, 0);
            self.occupied_node.resize(len, false);
            self.occupied_leaf.resize(len, false);
        }
    }

    fn is_node_occupied(&self, idx: usize) -> bool {
        self.occupied_node.get(idx).copied().unwrap_or(false)
    }

    fn is_leaf_occupied(&self, idx: usize) -> bool {
        self.occupied_leaf.get(idx).copied().unwrap_or(false)
    }

    fn offset_fits(
        &self,
        slot: usize,
        offset: usize,
        has_leaf: bool,
        children: &[(u8, usize)],
        placed: &[PlacedNode],
    ) -> bool {
        if has_leaf {
            let value_slot = slot ^ offset;
            if self.is_node_occupied(value_slot) || self.is_leaf_occupied(value_slot) {
                return false;
            }
        }

        for &(label, _) in children {
            let child_slot = slot ^ offset ^ usize::from(label);
            if self.is_node_occupied(child_slot) || self.is_leaf_occupied(child_slot) {
                return false;
            }
            // A new node slot must not become an unintended transition target
            // of an already placed node.
            for node in placed {
                if node.slot ^ node.offset ^ usize::from(label) == child_slot
                    && !node.child_labels.contains(&label)
                {
                    return false;
                }
            }
        }

        // Transitions of this node must not land on existing nodes.
        for node in placed {
            let label = self.units[node.slot] & 0xFF;
            if (slot ^ offset ^ label as usize) == node.slot {
                return false;
            }
        }
        // No self-loop on the incoming label.
        let incoming = self.units[slot] as u8;
        incoming == 0 || offset != usize::from(incoming)
    }
}

/// Encodes bytes with the standard base64 alphabet and `=` padding.
pub(crate) fn base64_encode(input: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).copied().map(u32::from).unwrap_or(0);
        let b2 = chunk.get(2).copied().map(u32::from).unwrap_or(0);
        let bits = (b0 << 16) | (b1 << 8) | b2;
        out.push(char::from(ALPHABET[((bits >> 18) & 63) as usize]));
        out.push(char::from(ALPHABET[((bits >> 12) & 63) as usize]));
        if chunk.len() > 1 {
            out.push(char::from(ALPHABET[((bits >> 6) & 63) as usize]));
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(char::from(ALPHABET[(bits & 63) as usize]));
        } else {
            out.push('=');
        }
    }
    out
}
