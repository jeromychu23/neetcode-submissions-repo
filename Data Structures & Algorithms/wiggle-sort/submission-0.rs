impl Solution {
    pub fn wiggle_sort(nums: &mut Vec<i32>) {
        nums.sort();
        let mut i = 1;
        while i < nums.len() {
            if i == nums.len() - 1 {
                break;
            }
            let cur = nums[i];
            let next = nums[i + 1];
            nums[i] = next;
            nums[i + 1] = cur;
            i += 2;
        }
    }
}

// [1, 2, 3, 4, 5, 6]
// [1, 3, 2, 5, 4, 6]
// [3, 6, 2, 5, 1, 4]

// [3, 5, 6, 6, 6, 8]
// [6, 8, 5, 6, 3, 6]

// [1, 2, 3, 4, 5]
// [2, 5, 1, 4, 3]