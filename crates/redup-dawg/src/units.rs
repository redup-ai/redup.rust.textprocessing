//! Bit operations on dictionary units.

/// Mask of the significant 32 bits.
pub(crate) const PRECISION_MASK: u32 = 0xFFFF_FFFF;
/// Leaf marker: the unit is a value, not a node.
const IS_LEAF_BIT: u32 = 1 << 31;
/// The node has a leaf child (the key ends at this node).
const HAS_LEAF_BIT: u32 = 1 << 8;
/// Offset extension bit.
const EXTENSION_BIT: u32 = 1 << 9;

/// Whether the unit has a leaf child (a key ends at this node).
pub(crate) fn has_leaf(base: u32) -> bool {
    (base & HAS_LEAF_BIT) != 0
}

/// Leaf value without the leaf marker bit.
pub(crate) fn value(base: u32) -> u32 {
    base & !IS_LEAF_BIT
}

/// Transition label (leaf marker and the low byte).
pub(crate) fn label(base: u32) -> u32 {
    base & (IS_LEAF_BIT | 0xFF)
}

/// Offset to child units.
pub(crate) fn offset(base: u32) -> u32 {
    ((base >> 10) << ((base & EXTENSION_BIT) >> 6)) & PRECISION_MASK
}
