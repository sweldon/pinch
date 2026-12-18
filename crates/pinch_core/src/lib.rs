//!  Welcome to pinch lib!

pub fn predict(w: f64, b: f64, x: f64) -> f64 {
    w * x + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_predict() {
        assert_eq!(predict(2.0, 1.0, 3.0), 7.0);
    }
}
