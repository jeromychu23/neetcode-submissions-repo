class Solution:
    def getHappyString(self, n: int, k: int) -> str:
        res = []

        def dfs(cur):
            if len(cur) == n:
                res.append(cur)
                return
            
            if cur[-1] == "a":
                dfs(cur + 'b')
                dfs(cur + 'c')
            elif cur[-1] == "b":
                dfs(cur + 'a')
                dfs(cur + 'c')
            else:
                dfs(cur + 'a')
                dfs(cur + 'b')
            
        dfs("a")
        dfs("b")
        dfs("c")
        return res[k - 1] if len(res) >= k else ""
