class Solution:
    def getHappyString(self, n: int, k: int) -> str:
        res = []

        def dfs(cur):
            if len(cur) == n:
                res.append(cur)
                return
            
            for c in "abc":
                if cur and cur[-1] == c:
                    continue
                
                dfs(cur + c)
        dfs("")
        return res[k - 1] if len(res) >= k else ""
