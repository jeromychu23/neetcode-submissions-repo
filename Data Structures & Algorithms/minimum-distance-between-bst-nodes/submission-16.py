# Definition for a binary tree node.
# class TreeNode:
#     def __init__(self, val=0, left=None, right=None):
#         self.val = val
#         self.left = left
#         self.right = right

class Solution:
    def minDiffInBST(self, root: Optional[TreeNode]) -> int:
        res = float('inf')
        
        def dfs(node):
            nonlocal res
            if not node:
                return None, None
            
            left_min, left_max = dfs(node.left)
            right_min, right_max = dfs(node.right)

            if left_max is not None:
                res = min(res, node.val - left_max)
            if right_min is not None:
                res = min(res, right_min - node.val)
            
            sub_min = left_min if left_min is not None else node.val
            sub_max = right_max if right_max is not None else node.val

            return sub_min, sub_max
        
        dfs(root)
        
        return res
