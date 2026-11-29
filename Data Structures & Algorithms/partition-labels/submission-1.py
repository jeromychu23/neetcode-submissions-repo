class Solution:
    def partitionLabels(self, s: str) -> List[int]:
        res = []
        records = {}
        for i, c in enumerate(s):
            records[c] = i
        
        start = 0
        end = 0
        for i, c in enumerate(s):
            end = max(end, records[c])
            
            if i == end:
                res.append(end - start + 1)
                start = i + 1

        return res
