use crate::node::Node;
use fxhash::FxHashMap;

#[derive(Default)]
pub struct Trie {
    nodes: FxHashMap<char, Box<Node>>,
}

impl Trie {
    pub fn new() -> Self {
        Trie {
            nodes: FxHashMap::default(),
        }
    }

    pub fn insert(&mut self, word: &str) -> bool {
        if word.is_empty() {
            return false;
        }
        if word.len() == 1 {
            return false;
        }

        let first_char = word.chars().next().unwrap();
        let last_index = word.chars().count() - 1;

        if !self.nodes.contains_key(&first_char) {
            self.nodes
                .insert(first_char, Node::new(first_char, false, None));
        }

        let mut node = self.nodes.get_mut(&first_char).unwrap().as_mut();
        for (i, c) in word.char_indices() {
            if i == 0 {
                continue;
            }

            if node.has_child(c) {
                node = node.get_child_mut(c).unwrap();
            } else {
                let word_length: Option<usize> = if i == last_index {
                    Some(last_index + 1)
                } else {
                    None
                };
                node.add_child(c, i == last_index, word_length);
                node = node.get_child_mut(c).unwrap()
            }
        }

        true
    }

    pub fn contains(&self, word: &str) -> bool {
        if word.is_empty() {
            return false;
        }

        let first_char = word.chars().next().unwrap();
        if word.len() == 1 || !self.nodes.contains_key(&first_char) {
            return false;
        }

        let mut node = self.nodes.get(&first_char).unwrap().as_ref();
        for (i, c) in word.char_indices() {
            if i == 0 {
                continue;
            }

            let node_option = node.get_child(c);
            if node_option.is_none() {
                return false;
            }

            node = node_option.unwrap();
        }

        true
    }

    pub fn harvest_words(&self, word: &str, amount: usize) -> Vec<String> {
        let mut chars = word.chars();
        let Some(first_char) = chars.next() else {
            return vec![];
        };

        let Some(mut node) = self.nodes.get(&first_char).map(|b| b.as_ref()) else {
            return vec![];
        };

        for c in chars {
            match node.get_child(c) {
                Some(next_node) => node = next_node,
                None => return vec![],
            }
        }

        let mut node_pointers: Vec<*const Node> = Vec::new();
        let mut stack: Vec<&Node> = vec![node];

        while let Some(stacked_node) = stack.pop() {
            if stacked_node.is_end_of_word {
                node_pointers.push(stacked_node as *const Node);
                // Собрали достаточное количество слов
                if node_pointers.len() == amount {
                    stack.clear();
                    break;
                }
            }

            if let Some(childrens) = &stacked_node.childrens {
                let values = childrens.values();
                for child in values {
                    stack.push(child.as_ref());
                }
            }
        }

        let mut words = Vec::with_capacity(node_pointers.len());
        for node_pointer in node_pointers {
            let mut current = unsafe { &*node_pointer };
            let mut chars_collection = Vec::with_capacity(current.word_length.unwrap_or(0));

            while current.has_parent() {
                chars_collection.push(current.char);
                current = unsafe { &*current.parent };
            }
            chars_collection.push(current.char);

            let built_word: String = chars_collection.into_iter().rev().collect();
            words.push(built_word);
        }

        words
    }

    pub fn shrink(&mut self) {
        self.nodes.shrink_to_fit();
        let mut stack = vec![];
        self.nodes.iter_mut().for_each(|(_, node)| {
            stack.push(node);
        });

        while let Some(node) = stack.pop() {
            if let Some(childrens) = &mut node.childrens {
                childrens.shrink_to_fit();

                childrens.iter_mut().for_each(|(_, node)| {
                    stack.push(node);
                })
            }
        }
    }
}

mod tests {
    #[allow(unused_imports)]
    use super::*;

    #[test]
    pub fn should_insert_word() {
        let mut trie = Trie::new();
        trie.insert("hello");
    }

    #[test]
    pub fn should_search() {
        let mut trie = Trie::new();

        trie.insert("hello");
        let contains = trie.contains("hello");

        assert!(contains);
    }

    #[test]
    pub fn should_not_contain() {
        let mut trie = Trie::new();

        trie.insert("hello");
        let contains = trie.contains("hellgate");

        assert!(!contains);
    }

    #[test]
    pub fn should_contain_prefix() {
        let mut trie = Trie::new();

        trie.insert("hello");
        let contains = trie.contains("hell");
        assert!(contains);
    }

    #[test]
    pub fn should_enumerate_words() {
        let mut trie = Trie::new();

        trie.insert("hello");
        trie.insert("world");
        trie.insert("hellokitty");
        trie.insert("hellgate");

        let words = trie.harvest_words("hell", 10);
        assert_eq!(words.len(), 3);
    }

    #[test]
    pub fn should_return_exact_word() {
        let mut trie = Trie::new();

        trie.insert("hello");
        trie.insert("world");
        trie.insert("hellokitty");
        trie.insert("hellgate");

        let words = trie.harvest_words("hellgate", 1);
        assert_eq!(words.len(), 1);
        assert_eq!(words[0], "hellgate");
    }
}
