//! GARCH(1,1) conditional variance recursion.

pub fn garch11_variance(returns: &[f64], omega: f64, alpha: f64, beta: f64) -> Vec<f64> {
    let n = returns.len();
    if n == 0 {
        return vec![];
    }
    let mut h = vec![0.0; n];
    // Seed with the sample variance about the mean, matching numpy's `var()`.
    let mean = returns.iter().sum::<f64>() / n as f64;
    let init = returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / n as f64;
    h[0] = init.max(1e-12);
    for t in 1..n {
        let r = returns[t - 1];
        h[t] = omega + alpha * r * r + beta * h[t - 1];
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_with_variance_about_the_mean() {
        // mean 2, population variance 2/3
        let h = garch11_variance(&[1.0, 2.0, 3.0], 0.1, 0.2, 0.5);
        assert!((h[0] - 2.0 / 3.0).abs() < 1e-12);
        assert!((h[1] - (0.1 + 0.2 + 0.5 * h[0])).abs() < 1e-12);
    }
}
