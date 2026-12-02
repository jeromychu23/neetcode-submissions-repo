impl Solution {
    pub fn max_length_between_equal_characters(s: String) -> i32 {
        let mut index = HashMap::new();
        let mut res = -1;

        for (i, c) in s.chars().enumerate() {
            if let Some(idx) = index.get(&c) {
                res = res.max((i - idx - 1) as i32);
            } else {
                index.insert(c, i);
            }
        }

        res
    }
}