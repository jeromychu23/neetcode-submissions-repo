impl Solution {
    pub fn permute_unique(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut res = Vec::new();
        let mut cur = Vec::new();
        let mut count = nums.iter().fold(HashMap::new(), |mut acc, &num| {
            *acc.entry(num).or_insert(0) += 1;
            acc
        });
        let keys: Vec<i32> = count.keys().copied().collect();
        
        fn backtracking(
            count: &mut HashMap<i32, i32>,
            keys: &Vec<i32>,
            size: usize,
            cur: &mut Vec<i32>,
            res: &mut Vec<Vec<i32>>,
        ) {
            if cur.len() == size {
                res.push(cur.clone());
                return;
            }

            for &n in keys {
                if count[&n] == 0 {
                    continue;
                }
                cur.push(n);
                *count.get_mut(&n).unwrap() -= 1;
                backtracking(count, keys, size, cur, res);
                cur.pop();
                *count.get_mut(&n).unwrap() += 1;
            }
        }
        backtracking(&mut count, &keys, nums.len(), &mut cur, &mut res);
        res
    }
}

