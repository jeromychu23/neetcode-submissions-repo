impl Solution {
    pub fn wiggle_sort(nums: &mut Vec<i32>) {
        for i in 1..nums.len() {
            if i % 2 != 0 && nums[i] < nums[i - 1] {
                nums.swap(i, i - 1);
            } else if i % 2 == 0 && nums[i] > nums[i - 1] {
                nums.swap(i, i - 1);
            }
        }
    }
}

