//! Key iterator backed by the guide table.

use crate::core::DawgData;
use crate::guide::Guide;

/// Key traversal state (`Completer` in the DAWG 0.8 format).
pub(crate) struct Completer<'a> {
    dic: &'a DawgData,
    guide: &'a Guide,
    /// Current key bytes accumulated from the start node.
    key: Vec<u8>,
    /// Stack of node indices along the current key.
    index_stack: Vec<usize>,
    /// Most recently found terminal node.
    last_index: usize,
}

impl<'a> Completer<'a> {
    /// Creates a new iterator that has not started yet.
    pub(crate) fn new(dic: &'a DawgData, guide: &'a Guide) -> Self {
        Self {
            dic,
            guide,
            key: Vec::new(),
            index_stack: Vec::new(),
            last_index: 0,
        }
    }

    /// Starts traversal from the node at `index` with the given key prefix.
    pub(crate) fn start(&mut self, index: usize, prefix: &[u8]) {
        self.key.clear();
        self.key.extend_from_slice(prefix);
        self.index_stack.clear();
        self.last_index = 0;
        if self.guide.size() > 0 {
            self.index_stack.push(index);
        }
    }

    /// Current key bytes.
    pub(crate) fn key(&self) -> &[u8] {
        &self.key
    }

    /// Value of the current key.
    pub(crate) fn value(&self) -> Option<u32> {
        self.dic.value(self.last_index)
    }

    /// Advances to the next key; returns `false` when traversal is complete.
    pub(crate) fn next(&mut self) -> bool {
        if self.index_stack.is_empty() {
            return false;
        }

        let mut index = match self.index_stack.last() {
            Some(&i) => i,
            None => return false,
        };

        if self.last_index != 0 {
            let child_label = self.guide.child(index);
            if child_label != 0 {
                match self.follow(child_label, index) {
                    Some(next) => index = next,
                    None => return false,
                }
            } else {
                loop {
                    let sibling_label = self.guide.sibling(index);
                    if !self.key.is_empty() {
                        self.key.pop();
                    }
                    self.index_stack.pop();
                    index = match self.index_stack.last() {
                        Some(&i) => i,
                        None => return false,
                    };
                    if sibling_label != 0 {
                        match self.follow(sibling_label, index) {
                            Some(next) => {
                                index = next;
                                break;
                            }
                            None => return false,
                        }
                    }
                }
            }
        }

        self.find_terminal(index)
    }

    fn follow(&mut self, label: u8, index: usize) -> Option<usize> {
        let next_index = self.dic.follow_char(label as u32, index)?;
        self.key.push(label);
        self.index_stack.push(next_index);
        Some(next_index)
    }

    fn find_terminal(&mut self, mut index: usize) -> bool {
        while !self.dic.has_value(index) {
            let label = self.guide.child(index);
            match self.dic.follow_char(label as u32, index) {
                Some(next) => {
                    index = next;
                    self.key.push(label);
                    self.index_stack.push(index);
                }
                None => return false,
            }
        }
        self.last_index = index;
        true
    }
}
