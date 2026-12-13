class Solution:
    def maxProduct(self, s: str) -> int:
        def backtracking(s1, s2, i):
            if i == len(s):
                if s1 == s1[::-1] and s2 == s2[::-1]:
                    return len(s1) * len(s2)
                return 0
            
            add_s1 = backtracking(s1 + s[i], s2, i + 1)
            add_s2 = backtracking(s1, s2 + s[i], i + 1)
            skip = backtracking(s1, s2, i + 1)

            return max(add_s1, add_s2, skip)
        
        return backtracking("", "", 0)