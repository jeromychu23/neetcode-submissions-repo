class Solution:
    def numTilePossibilities(self, tiles: str) -> int:
        count = Counter(tiles)

        def dfs():
            res = 0

            for t in count:
                if count[t] == 0:
                    continue
                count[t] -= 1
                res += 1
                res += dfs()
                count[t] += 1
            
            return res
        
        return dfs()