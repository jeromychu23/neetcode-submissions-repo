impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        let mut res = 0;
        let mut buy = i32::MAX;

        for (i, &price) in prices.iter().enumerate() {
            buy = buy.min(price);
            if (i < prices.len() - 1 && price > prices[i + 1]) || (i == prices.len() - 1) {
                res += prices[i] - buy;
                buy = i32::MAX;
            }
        }
        res
    }
}
