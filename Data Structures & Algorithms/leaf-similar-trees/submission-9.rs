// Definition for a binary tree node.
// #[derive(Debug, PartialEq, Eq)]
// pub struct TreeNode {
//     pub val: i32,
//     pub left: Option<Rc<RefCell<TreeNode>>>,
//     pub right: Option<Rc<RefCell<TreeNode>>>,
// }
//
// impl TreeNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         TreeNode {
//             val,
//             left: None,
//             right: None,
//         }
//     }
// }

impl Solution {
    pub fn leaf_similar(root1: Option<Rc<RefCell<TreeNode>>>, root2: Option<Rc<RefCell<TreeNode>>>) -> bool {
        let mut leaf1 = vec![];
        let mut leaf2 = vec![];
        Self::dfs(&root1, &mut leaf1);
        Self::dfs(&root2, &mut leaf2);
        leaf1 == leaf2
    }
    fn dfs(node: &Option<Rc<RefCell<TreeNode>>>, leaf: &mut Vec<i32>) {
        if let Some(n) = node {
            let n = n.borrow();
            if n.left.is_none() && n.right.is_none() {
                leaf.push(n.val);
                return;
            }
            Self::dfs(&n.left, leaf);
            Self::dfs(&n.right, leaf);
        }
    }
}
