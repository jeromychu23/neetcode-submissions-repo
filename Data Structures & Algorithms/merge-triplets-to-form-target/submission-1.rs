impl Solution {
    pub fn merge_triplets(triplets: Vec<Vec<i32>>, target: Vec<i32>) -> bool {
        let mut res = vec![0;3];

        for trip in triplets {
            if trip[0] > target[0] || trip[1] > target[1] || trip[2] > target[2] {
                continue;
            }
            for i in 0..3 {
                res[i] = res[i].max(trip[i]);
            }
        }
        res == target
    }
}
