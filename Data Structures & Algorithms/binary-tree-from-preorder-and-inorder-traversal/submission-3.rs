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

use std::rc::Rc;
use std::cell::RefCell;

impl Solution {
    pub fn build_tree(preorder: Vec<i32>, inorder: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        let record: HashMap<i32, usize> = inorder.iter().enumerate().map(|x| (*x.1, x.0)).collect();
        let mut pre_idx = 0;

        fn dfs(
            preorder: &[i32],
            record: &HashMap<i32, usize>,
            pre_idx: &mut usize,
            left: usize,
            right: usize,
        ) -> Option<Rc<RefCell<TreeNode>>> {
            if left >= right {
                return None;
            }
            let node_val = preorder[*pre_idx];
            *pre_idx += 1;
            let mid = record[&node_val];
            let mut root = TreeNode::new(node_val);
            root.left = dfs(preorder, record, pre_idx, left, mid);
            root.right = dfs(preorder, record, pre_idx, mid + 1, right);
            Some(Rc::new(RefCell::new(root)))
        }

        dfs(&preorder, &record, &mut pre_idx, 0, inorder.len())
    }
}
