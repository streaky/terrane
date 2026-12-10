pub struct Tree { children: Vec<Tree> }
pub fn child_count(tree: &Tree) -> usize { tree.children.len() }
