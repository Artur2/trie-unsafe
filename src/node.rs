use fxhash::FxHashMap;
use std::ptr;

pub struct Node {
    pub char: char,
    pub parent: *const Node,
    pub childrens: Option<FxHashMap<char, Box<Node>>>,
    pub is_end_of_word: bool,
    pub word_length: Option<usize>,
}

impl Node {
    pub fn new(char: char, is_end_of_word: bool, word_length: Option<usize>) -> Box<Node> {
        Box::new(Node {
            char,
            parent: ptr::null(),
            childrens: None,
            is_end_of_word,
            word_length,
        })
    }

    pub fn add_child(&mut self, char: char, is_end_of_word: bool, word_length: Option<usize>) {
        let mut new_node = Node::new(char, is_end_of_word, word_length);
        new_node.parent = self as *const Node;
        if self.childrens.is_none() {
            self.childrens = Some(FxHashMap::default());
            self.childrens.as_mut().unwrap().insert(char, new_node);
        } else {
            self.childrens.as_mut().unwrap().insert(char, new_node);
        }
    }

    pub fn has_child(&self, char: char) -> bool {
        if let Some(childrens) = self.childrens.as_ref() {
            return childrens.contains_key(&char);
        }

        false
    }

    pub fn has_parent(&self) -> bool {
        !self.parent.is_null()
    }

    pub fn get_child(&self, char: char) -> Option<&Node> {
        if let Some(childrens) = self.childrens.as_ref()
            && childrens.contains_key(&char)
        {
            return Some(childrens.get(&char).unwrap().as_ref());
        }

        None
    }

    pub fn get_child_mut(&mut self, char: char) -> Option<&mut Node> {
        if let Some(childrens) = self.childrens.as_mut()
            && childrens.contains_key(&char)
        {
            return Some(childrens.get_mut(&char).unwrap());
        }

        None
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
