use std::collections::HashMap;
#[derive(Debug)]
struct TrieNode {
    chs: HashMap<char, TrieNode>,
    value: Option<i32>,
}
#[derive(Debug)]
struct Trie {
    root: TrieNode,
}
impl Trie {
    fn new() -> Trie {
        Trie {
            root: TrieNode {
                chs: HashMap::new(),
                value: None,
            },
        }
    }
    fn add_string(&mut self, string: String, value: i32) {
        let mut current_node = &mut self.root;
        for c in string.chars() {
            current_node = current_node.chs.entry(c).or_insert(TrieNode {
                chs: HashMap::new(),
                value: None,
            });
        }
        current_node.value = Some(value);
    }
    fn length(&self) -> usize {
        fn count(node: &TrieNode) -> usize {
            let self_count = if node.value.is_some() { 1 } else { 0 };
            self_count + node.chs.values().map(count).sum::<usize>()
        }
        count(&self.root)
    }

    fn iter(&self) -> Vec<(char, Option<i32>)> {
        self.root
            .chs
            .iter()
            .map(|(c, node)| (*c, node.value))
            .collect()
    }

    fn find(&self, key: &String) -> Option<&TrieNode> {
        let mut current_node = &self.root;
        for c in key.chars() {
            match current_node.chs.get(&c) {
                Some(node) => current_node = node,
                None => return None,
            }
        }
        Some(current_node)
    }

    fn delete(&mut self, key: &String) -> Option<i32> {
        fn helper(node: &mut TrieNode, key: &[char], depth: usize) -> Option<i32> {
            if depth == key.len() {
                let old = node.value.take();
                return old;
            }

            let c = key[depth];
            if let Some(child) = node.chs.get_mut(&c) {
                let result = helper(child, key, depth + 1);

                // prune child if empty (if it has no children and its value is None)
                if child.chs.is_empty() && child.value.is_none() {
                    node.chs.remove(&c);
                }

                return result;
            }

            None
        }

        let chars: Vec<char> = key.chars().collect();
        helper(&mut self.root, &chars, 0)
    }
}
fn main() {
    let mut trie = Trie::new();
    trie.add_string("B".to_string(), 1);
    trie.add_string("Bar".to_string(), 2);
    println!("{:#?}", trie);
    println!("Length: {}", trie.length());

    println!("Find Bar: {:?}", trie.find(&"Bar".to_string()));
    println!("Delete B: {:?}", trie.delete(&"B".to_string()));
    println!("Length after delete: {}", trie.length());
}
