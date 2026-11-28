impl Solution {
    pub fn is_n_straight_hand(mut hand: Vec<i32>, group_size: i32) -> bool {
        if hand.len() % group_size as usize != 0 {
            return false;
        }
        hand.sort_unstable();
        let mut count = HashMap::new();
        for &num in &hand {
            *count.entry(num).or_insert(0) += 1;
        }

        for num in hand {
            if count[&num] == 0 {
                continue;
            }
            for i in num..num + group_size {
                if let Some(c) = count.get_mut(&i) {
                    if *c == 0 {
                        return false;
                    } else {
                        *c -= 1;
                    }
                } else {
                    return false;
                }
            }
        }
        true
    }
}
