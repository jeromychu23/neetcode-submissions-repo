impl Solution {
    pub fn partition_labels(s: String) -> Vec<i32> {
        let mut records = HashMap::new();
        for (i, c) in s.chars().enumerate() {
            records.insert(c, i);
        }

        let mut res = Vec::new();
        let (mut start, mut end) = (0, 0);
        for (i, c) in s.chars().enumerate() {
            end = end.max(records[&c]);

            if i == end {
                res.push((end - start + 1) as i32);
                start = i + 1;
            }
        }
        res
    }
}
