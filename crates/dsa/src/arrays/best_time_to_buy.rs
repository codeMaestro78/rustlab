/// Returns the maximum profit from a single buy-sell transaction.
/// Returns 0 if no profit is possible. Profits above `i32::MAX` saturate.
pub fn max_profit(prices: &[i32]) -> i32 {
    let mut min_price = i32::MAX;
    let mut max_profit = 0_i32;

    for &price in prices {
        if price < min_price {
            min_price = price;
        } else {
            max_profit = max_profit.max(price.saturating_sub(min_price));
        }
    }
    max_profit
}

#[cfg(test)]
mod tests {
    use super::max_profit;

    #[test]
    fn basic() {
        assert_eq!(max_profit(&[7, 1, 5, 3, 6, 4]), 5);
        assert_eq!(max_profit(&[7, 6, 4, 3, 1]), 0);
        assert_eq!(max_profit(&[]), 0);
        assert_eq!(max_profit(&[i32::MIN, i32::MAX]), i32::MAX);
    }
}
