//! Welcome to pinch lib!
//!
//! Linear regression by learning the straight line that best fits a set of points,
//! and repeatedly nudging w and b to shrink the MSE loss.
//!
//! Becomes our training loop for the LLM;
//! this predict → loss → gradients → update pattern is the same loop the LLM will train with.
//!
//! w sets how steep the line is, b sets where it crosses the y-axis
//! mse measures how far the line is from the points (error)
//! learning: gradients (to come) nudge w and b repeatedly to shrink that loss / error

/// Computes the line from our input
///
/// w is weight: slope, how much y changes when x goes up by 1
/// b is bias: intercept, where line crosses y-axis, value of y when x = 0
/// x is input (feature): thing you know (eg house's size)
/// output: is what you're trying to guess. Target is the true answer, what you compare with
/// this functions output
pub fn predict(w: f64, b: f64, x: f64) -> f64 {
    w * x + b
}

/// Just get the mean
///
/// Empty is none because you cant divide by 0
pub fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }

    Some(values.iter().sum::<f64>() / values.len() as f64)
}

/// Given predictions and targets, measure the loss (gap b/w the two)
///
/// Squaring errors makes every error positive, and punishes big misses more.
///
/// # Panics
///
/// When prediction and target lengths are different because you cant pair up
/// different sizes
pub fn mse(preds: &[f64], targets: &[f64]) -> f64 {
    if preds.len() != targets.len() {
        panic!("Predictions and targets must be of the same length");
    }

    let paired_up = preds.iter().zip(targets.iter());
    let sq_err = paired_up.map(|(p, t)| (p - t).powi(2));
    let gathered = sq_err.collect::<Vec<f64>>();
    mean(&gathered).expect("Need a value for gathered squared errors")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mean() {
        assert_eq!(mean(&[1.0, 2.0, 3.0, 4.0]), Some(2.5));
    }

    #[test]
    fn test_mean_empty() {
        assert_eq!(mean(&[]), None);
    }

    #[test]
    fn test_predict() {
        assert_eq!(predict(2.0, 1.0, 3.0), 7.0);
    }

    #[test]
    fn test_mse() {
        assert_eq!(mse(&[1.0, 2.0], &[1.0, 4.0]), 2.0);
    }

    #[test]
    fn test_mse_approx() {
        let actual = mse(&[0.1, 0.2], &[0.0, 0.0]);
        assert!((actual - 0.025).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_panic_when_lists_unequal() {
        mse(&[1.0, 2.0], &[1.0]);
    }
}
