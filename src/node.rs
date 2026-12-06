use fxhash::FxHashMap;
use std::ptr;

pub struct Node {
    pub char: char,
    pub parent: *const Node,
    pub childrens: FxHashMap<char, Box<Node>>,
    pub is_end_of_word: bool,
    pub word_length: Option<usize>,
}

impl Node {
    pub fn new(char: char, is_end_of_word: bool, word_length: Option<usize>) -> Box<Node> {
        Box::new(Node {
            char,
            parent: ptr::null(),
            childrens: FxHashMap::default(),
            is_end_of_word,
            word_length,
        })
    }

    pub fn add_child(&mut self, char: char, is_end_of_word: bool, word_length: Option<usize>) {
        let mut new_node = Node::new(char, is_end_of_word, word_length);
        new_node.parent = self as *const Node;
        self.childrens.insert(char, new_node);
    }

    pub fn has_child(&self, char: char) -> bool {
        self.childrens.contains_key(&char)
    }

    pub fn has_parent(&self) -> bool {
        !self.parent.is_null()
    }

    pub fn get_child(&self, char: char) -> Option<&Node> {
        self.childrens.get(&char).map(|b| b.as_ref())
    }

    pub fn get_child_mut(&mut self, char: char) -> Option<&mut Node> {
        self.childrens.get_mut(&char).map(|b| b.as_mut())
    }
}

mod tests {
    #[allow(unused_imports)]
    use super::*;

    #[test]
    pub fn should_create_childs_without_errors() {
        let mut node = Node::new('a', false, None);
        node.add_child('n', true, None);

        let child = node.get_child('n');
        assert!(child.is_some());
    }

    #[test]
    pub fn should_has_parent() {
        let mut node = Node::new('a', false, None);
        node.add_child('n', true, None);

        let child = node.get_child('n');
        assert!(child.is_some());

        let unwrapped = child.unwrap();
        assert!(unwrapped.has_parent())
    }
}
