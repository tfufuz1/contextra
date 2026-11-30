//! Präfixbaum (Trie) für effiziente Wörterbuchabfragen und Teilwortsuche.

// ANCHOR[contextra-text:MORPH-010]
/// Knoten im Präfixbaum zur Repräsentation von Buchstabenfolgen deutscher Wörter.
#[derive(Default, Debug, Clone)]
pub struct TrieNode {
    /// Zeigt an, ob an diesem Knoten ein vollständiges Wort aus dem Wörterbuch endet.
    pub is_terminal: bool,
    /// Kindknoten, indiziert nach Folgezeichen.
    pub children: std::collections::HashMap<char, TrieNode>,
}

// ANCHOR[contextra-text:MORPH-011]
/// Präfixbaum (Trie) für schnelle O(m)-Wörterbuchabfragen (m = Wortlänge).
#[derive(Default, Debug, Clone)]
pub struct Trie {
    root: TrieNode,
}

impl Trie {
    // ANCHOR[contextra-text:MORPH-012]
    /// Erzeugt einen leeren Präfixbaum.
    pub fn new() -> Self {
        Self::default()
    }

    // ANCHOR[contextra-text:MORPH-013]
    /// Fügt ein Wort zeichenweise in den Baum ein und markiert den Endknoten als terminal.
    pub fn insert(&mut self, word: &str) {
        let mut curr = &mut self.root;
        for ch in word.chars() {
            curr = curr.children.entry(ch).or_default();
        }
        curr.is_terminal = true;
    }

    // ANCHOR[contextra-text:MORPH-014]
    /// Prüft, ob ein Wort exakt als terminaler Eintrag im Baum enthalten ist.
    pub fn contains(&self, word: &str) -> bool {
        let mut curr = &self.root;
        for ch in word.chars() {
            if let Some(next) = curr.children.get(&ch) {
                curr = next;
            } else {
                return false;
            }
        }
        curr.is_terminal
    }

    // ANCHOR[contextra-text:MORPH-015]
    /// Prüft, ob im Baum mindestens ein Wort existiert, das mit dem übergebenen Präfix beginnt.
    pub fn starts_with(&self, prefix: &str) -> bool {
        let mut curr = &self.root;
        for ch in prefix.chars() {
            if let Some(next) = curr.children.get(&ch) {
                curr = next;
            } else {
                return false;
            }
        }
        true
    }
}

/// Kompakter Knoten für den cache-lokalen [`FlatTrie`] (WP-15).
#[derive(Clone, Copy, Debug, Default)]
struct FlatTrieNode {
    /// Start-Index der ausgehenden Kanten im globalen `edges`-Array.
    edges_start: u32,
    /// Anzahl der ausgehenden Kanten dieses Knotens.
    edges_len: u16,
    /// Markiert, ob an diesem Knoten ein vollständiges Wörterbuch-Wort endet.
    is_terminal: bool,
}

/// Cache-lokaler, flacher Byte-Trie ohne `HashMap`-Pointer-Chasing (WP-15).
///
/// Speichert alle Knoten in einem zusammenhängenden `Vec<FlatTrieNode>` und alle
/// ausgehenden Kanten sortiert nach `(parent, byte)` in einem `Vec<(u8, u32)>`.
/// Ermöglicht inkrementelles Präfix-Stepping (`step(node, byte)`) in O(1) ohne Allokationen.
#[derive(Clone, Debug)]
pub struct FlatTrie {
    nodes: Vec<FlatTrieNode>,
    edges: Vec<(u8, u32)>,
}

/// Interner Builder-Knoten für die einmalige Konstruktion eines [`FlatTrie`].
#[derive(Default)]
struct BuilderNode {
    is_terminal: bool,
    children: Vec<(u8, usize)>,
}

impl FlatTrie {
    /// Erzeugt einen leeren [`FlatTrie`].
    pub fn empty() -> Self {
        Self {
            nodes: vec![FlatTrieNode::default()],
            edges: Vec::new(),
        }
    }

    /// Baut einen kompakten [`FlatTrie`] aus einem Iterator über Wörter (UTF-8-Bytes).
    pub fn from_words<I, S>(words: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut builder = vec![BuilderNode::default()];
        for word in words {
            Self::insert_builder(&mut builder, word.as_ref().as_bytes());
        }
        Self::compile_builder(&builder)
    }

    /// Erzeugt einen erweiterten [`FlatTrie`], der alle bisherigen Wörter plus `extra_words` enthält.
    pub fn extended_with<I, S>(&self, extra_words: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut builder = vec![BuilderNode::default()];
        // Bestehende Wörter per iterativem DFS zurück in den Builder kopieren.
        let mut stack: Vec<(u32, usize)> = vec![(0, 0)];
        let mut buf: Vec<u8> = Vec::with_capacity(64);
        while let Some((node_idx, edge_offset)) = stack.last_mut() {
            let node = self.nodes[*node_idx as usize];
            if *edge_offset == 0 && node.is_terminal && !buf.is_empty() {
                Self::insert_builder(&mut builder, &buf);
            }
            if *edge_offset < node.edges_len as usize {
                let (byte, child_idx) = self.edges[node.edges_start as usize + *edge_offset];
                *edge_offset += 1;
                buf.push(byte);
                stack.push((child_idx, 0));
            } else {
                stack.pop();
                buf.pop();
            }
        }
        for word in extra_words {
            Self::insert_builder(&mut builder, word.as_ref().as_bytes());
        }
        Self::compile_builder(&builder)
    }

    fn insert_builder(builder: &mut Vec<BuilderNode>, bytes: &[u8]) {
        let mut curr = 0usize;
        for &b in bytes {
            let next_opt = builder[curr]
                .children
                .iter()
                .find(|(ch, _)| *ch == b)
                .map(|(_, idx)| *idx);
            curr = if let Some(idx) = next_opt {
                idx
            } else {
                let new_idx = builder.len();
                builder.push(BuilderNode::default());
                builder[curr].children.push((b, new_idx));
                new_idx
            };
        }
        builder[curr].is_terminal = true;
    }

    fn compile_builder(builder: &[BuilderNode]) -> Self {
        let mut nodes = Vec::with_capacity(builder.len());
        let total_edges: usize = builder.iter().map(|n| n.children.len()).sum();
        let mut edges = Vec::with_capacity(total_edges);

        // BFS-Reihenfolge verbessert L1-Cache-Lokalität für kurze Präfixe.
        let mut bfs_order = Vec::with_capacity(builder.len());
        let mut remap = vec![0u32; builder.len()];
        bfs_order.push(0usize);
        let mut head = 0usize;
        while head < bfs_order.len() {
            let b_idx = bfs_order[head];
            remap[b_idx] = head as u32;
            head += 1;
            let mut sorted_children = builder[b_idx].children.clone();
            sorted_children.sort_unstable_by_key(|(b, _)| *b);
            for &(_, child_b_idx) in &sorted_children {
                bfs_order.push(child_b_idx);
            }
        }

        for &b_idx in &bfs_order {
            let b_node = &builder[b_idx];
            let edges_start = edges.len() as u32;
            let mut sorted_children = b_node.children.clone();
            sorted_children.sort_unstable_by_key(|(b, _)| *b);
            for &(byte, child_b_idx) in &sorted_children {
                edges.push((byte, remap[child_b_idx]));
            }
            nodes.push(FlatTrieNode {
                edges_start,
                edges_len: sorted_children.len() as u16,
                is_terminal: b_node.is_terminal,
            });
        }

        Self { nodes, edges }
    }

    /// Liefert den Wurzel-Knotenindex (`0`).
    #[inline]
    pub const fn root(&self) -> u32 {
        0
    }

    /// Prüft, ob der angegebene Knoten ein terminales Wörterbuch-Wort markiert.
    #[inline]
    pub fn is_terminal(&self, node: u32) -> bool {
        self.nodes
            .get(node as usize)
            .map(|n| n.is_terminal)
            .unwrap_or(false)
    }

    /// Geht im Trie einen einzelnen Byte-Schritt ab `node` weiter.
    ///
    /// Verwendet lineare Suche bei `<= 8` Kanten (cache-optimal) und binäre Suche darüber.
    #[inline]
    pub fn step(&self, node: u32, byte: u8) -> Option<u32> {
        let n = *self.nodes.get(node as usize)?;
        let start = n.edges_start as usize;
        let len = n.edges_len as usize;
        if len == 0 {
            return None;
        }
        let slice = &self.edges[start..start + len];
        if len <= 8 {
            for &(b, next) in slice {
                if b == byte {
                    return Some(next);
                }
                if b > byte {
                    return None;
                }
            }
            None
        } else {
            slice
                .binary_search_by_key(&byte, |&(b, _)| b)
                .ok()
                .map(|idx| slice[idx].1)
        }
    }

    /// Prüft, ob ein Wort exakt im FlatTrie enthalten ist.
    #[inline]
    pub fn contains(&self, word: &str) -> bool {
        let mut curr = self.root();
        for &b in word.as_bytes() {
            match self.step(curr, b) {
                Some(next) => curr = next,
                None => return false,
            }
        }
        self.is_terminal(curr)
    }

    /// Prüft, ob ein Präfix im FlatTrie existiert.
    #[inline]
    pub fn starts_with(&self, prefix: &str) -> bool {
        let mut curr = self.root();
        for &b in prefix.as_bytes() {
            match self.step(curr, b) {
                Some(next) => curr = next,
                None => return false,
            }
        }
        true
    }
}
