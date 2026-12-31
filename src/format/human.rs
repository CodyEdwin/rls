//! Human-readable byte sizes.

const UNITS: [&str; 5] = ["B", "K", "M", "G", "T"];

/// Format a byte count like `541B`, `4.0K`, `1.5M`.
pub fn human(n: u64) -> String {
    let mut value = n as f64;
    for (i, unit) in UNITS.iter().enumerate() {
        if value < 1024.0 || i == UNITS.len() - 1 {
            return if i == 0 {
                format!("{}B", n)
            } else {
                format!("{:.1}{}", value, unit)
            };
        }
        value /= 1024.0;
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sizes() {
        assert_eq!(human(0), "0B");
        assert_eq!(human(541), "541B");
        assert_eq!(human(1023), "1023B");
        assert_eq!(human(1024), "1.0K");
        assert_eq!(human(4096), "4.0K");
        assert_eq!(human(1024 * 1024), "1.0M");
        assert_eq!(human(3 * 1024 * 1024 * 1024), "3.0G");
        assert_eq!(human(1024u64.pow(4)), "1.0T");
    }
}
