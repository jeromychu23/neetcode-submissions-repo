impl Solution {
    pub fn get_happy_string(n: i32, k: i32) -> String {
        let mut res = Vec::new();
        let mut cur = "".to_string();

        fn dfs(res: &mut Vec<String>, cur: &mut String, n: usize) {
            if cur.len() == n {
                res.push(cur.clone());
                return;
            }
            for c in "abc".chars() {
                if cur.chars().last() == Some(c) {
                    continue;
                }
                cur.push(c);
                dfs(res, cur, n);
                cur.pop();
            }
        }
        dfs(&mut res, &mut cur, n as usize);
        match res.get((k - 1) as usize) {
            Some(ans) => ans.clone(),
            None => "".to_string()
        }
    }
}
