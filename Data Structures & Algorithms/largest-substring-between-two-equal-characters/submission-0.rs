impl Solution {
    pub fn max_length_between_equal_characters(s: String) -> i32 {
        let mut last_index = HashMap::new();
        for (i, c) in s.chars().enumerate() {
            last_index.insert(c, i);
        }

        let mut res = -1;
        for (i, c) in s.chars().enumerate() {
            let len = (last_index[&c] - i - 1) as i32;
            res = res.max(len)
        }
        res
    }
}