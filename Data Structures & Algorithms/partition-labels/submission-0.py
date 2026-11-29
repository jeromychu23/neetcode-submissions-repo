class Solution:
    def partitionLabels(self, s: str) -> List[int]:
        res = []
        records = {}
        for i, c in enumerate(s):
            cur = records.get(c, [i, 0])
            cur[1] = max(cur[1], i)
            records[c] = cur
        
        interval = [0, 0]
        for c in s:
            if interval[1] > records[c][0]:
                interval[1] = max(records[c][1], interval[1])
                continue

            if interval[1] < records[c][0]:
                res.append(interval[1] - interval[0] + 1)
                interval = [records[c][0], records[c][1]]
                continue

            interval[0] = min(records[c][0], interval[0])
            interval[1] = max(records[c][1], interval[1])
            
        res.append(interval[1] - interval[0] + 1)
        return res
