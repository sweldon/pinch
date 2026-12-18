//!  Welcome to pinch lib!

pub fn predict(w: f64, b: f64, x: f64) -> f64 {
    w * x + b
}

pub fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }

    Some(values.iter().sum::<f64>() / values.len() as f64)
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
}
