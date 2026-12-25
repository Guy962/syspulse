#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// A value together with how it was obtained, or why it is unavailable.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Reading<T> {
    Measured { value: T, source: String },
    Reported { value: T, source: String },
    Estimated { value: T, source: String },
    Unavailable { reason: String },
}

#[cfg(test)]
mod tests {
    use super::Reading;

    #[test]
    fn serializes_a_measured_value_with_its_source() {
        let reading = Reading::Measured {
            value: 42,
            source: "system sensor".to_owned(),
        };

        assert_eq!(
            serde_json::to_string(&reading).unwrap(),
            r#"{"status":"measured","value":42,"source":"system sensor"}"#
        );
    }

    #[test]
    fn preserves_reported_and_estimated_provenance() {
        let reported = Reading::Reported {
            value: "Example".to_owned(),
            source: "user input".to_owned(),
        };
        let estimated = Reading::Estimated {
            value: 75,
            source: "derived from measured values".to_owned(),
        };

        assert_eq!(
            serde_json::from_str::<Reading<String>>(
                &serde_json::to_string(&reported).unwrap()
            )
            .unwrap(),
            reported
        );
        assert_eq!(
            serde_json::from_str::<Reading<u8>>(
                &serde_json::to_string(&estimated).unwrap()
            )
            .unwrap(),
            estimated
        );
    }

    #[test]
    fn unavailable_reading_has_a_reason_instead_of_a_value() {
        let reading: Reading<u32> = Reading::Unavailable {
            reason: "permission denied".to_owned(),
        };

        assert_eq!(
            serde_json::to_string(&reading).unwrap(),
            r#"{"status":"unavailable","reason":"permission denied"}"#
        );
    }
}
