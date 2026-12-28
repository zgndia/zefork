use std::{str::FromStr, sync::LazyLock};

use anyhow::{bail, Context};
use regex::Regex;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub struct LengthValue {
  pub amount: f32,
  pub unit: LengthUnit,
}

#[derive(Debug, Deserialize, Clone, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LengthUnit {
  Percentage,
  Pixel,
}

impl LengthValue {
  pub fn to_px(&self, total_px: i32) -> i32 {
    match self.unit {
      LengthUnit::Percentage => {
        (self.amount / 100. * total_px as f32) as i32
      }
      LengthUnit::Pixel => self.amount as i32,
    }
  }

  pub fn to_px_scaled(&self, total_px: i32, scale_factor: f32) -> i32 {
    match self.unit {
      LengthUnit::Percentage => self.to_px(total_px),
      LengthUnit::Pixel => (scale_factor * self.amount) as i32,
    }
  }
}

impl FromStr for LengthValue {
  type Err = anyhow::Error;

  /// Parses a string containing a number followed by a unit (`px`, `%`).
  /// Allows for negative and fractional numbers. Bare numbers are pixels
  /// and surrounding whitespace is ignored.
  ///
  /// Example:
  /// ```
  /// LengthValue::from_str("100px") // { amount: 100.0, unit: LengthUnit::Pixel }
  /// LengthValue::from_str("50.5%") // { amount: 50.5, unit: LengthUnit::Percentage }
  /// ```
  fn from_str(unparsed: &str) -> anyhow::Result<Self> {
    static LENGTH: LazyLock<Regex> = LazyLock::new(|| {
      Regex::new(r"\A([+-]?[0-9]+(?:\.[0-9]+)?)(%|px)?\z")
        .expect("Invalid regex.")
    });

    let err_msg = format!(
      "Not a valid length value '{}'. Must be of format '10px' or '10%'.",
      unparsed
    );

    let captures = LENGTH
      .captures(unparsed.trim())
      .context(err_msg.to_string())?;

    let unit_str = captures.get(2).map_or("", |m| m.as_str());
    let unit = match unit_str {
      "px" | "" => LengthUnit::Pixel,
      "%" => LengthUnit::Percentage,
      _ => bail!(err_msg),
    };

    let amount = captures
      .get(1)
      .and_then(|amount_str| f32::from_str(amount_str.into()).ok())
      .context(err_msg.to_string())?;

    Ok(LengthValue { amount, unit })
  }
}

impl Serialize for LengthValue {
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    let s = match self.unit {
      LengthUnit::Percentage => format!("{}%", self.amount),
      LengthUnit::Pixel => format!("{}px", self.amount),
    };

    serializer.serialize_str(&s)
  }
}

impl<'de> Deserialize<'de> for LengthValue {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    let s = String::deserialize(deserializer)?;
    LengthValue::from_str(&s).map_err(serde::de::Error::custom)
  }
}

impl Default for LengthValue {
  fn default() -> Self {
    Self {
      amount: 0.,
      unit: LengthUnit::Pixel,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::str::FromStr;

  use super::{LengthUnit, LengthValue};

  #[test]
  fn parses_valid_and_rejects_invalid_length_values() {
    assert_eq!(
      LengthValue::from_str("100px").unwrap(),
      LengthValue {
        amount: 100.0,
        unit: LengthUnit::Pixel,
      }
    );
    assert_eq!(
      LengthValue::from_str("50.5%").unwrap(),
      LengthValue {
        amount: 50.5,
        unit: LengthUnit::Percentage,
      }
    );
    assert_eq!(
      LengthValue::from_str("-12px").unwrap(),
      LengthValue {
        amount: -12.0,
        unit: LengthUnit::Pixel,
      }
    );
    assert_eq!(
      LengthValue::from_str("24").unwrap(),
      LengthValue {
        amount: 24.0,
        unit: LengthUnit::Pixel,
      }
    );
    assert_eq!(
      LengthValue::from_str("  +2%  ").unwrap(),
      LengthValue {
        amount: 2.0,
        unit: LengthUnit::Percentage,
      }
    );
    assert!(LengthValue::from_str("abc").is_err());
    assert!(LengthValue::from_str("").is_err());
  }

  #[test]
  fn rejects_partial_matches() {
    for input in
      ["100em", "foo10bar", "50%extra", "12.5.3px", "10px%", "1 px"]
    {
      assert!(LengthValue::from_str(input).is_err(), "{input}");
    }
  }

  #[test]
  fn converts_and_serializes_length_values() {
    let px = LengthValue {
      amount: 48.0,
      unit: LengthUnit::Pixel,
    };
    let pct = LengthValue {
      amount: 25.0,
      unit: LengthUnit::Percentage,
    };

    assert_eq!(px.to_px(1000), 48);
    assert_eq!(px.to_px_scaled(1000, 1.5), 72);
    assert_eq!(pct.to_px(800), 200);
    assert_eq!(pct.to_px_scaled(800, 2.0), 200);
    assert_eq!(LengthValue::default().to_px(500), 0);

    let px_json = serde_json::to_string(&px).unwrap();
    assert_eq!(px_json, "\"48px\"");
    assert_eq!(serde_json::from_str::<LengthValue>(&px_json).unwrap(), px);

    let pct_json = serde_json::to_string(&pct).unwrap();
    assert_eq!(pct_json, "\"25%\"");
    assert_eq!(
      serde_json::from_str::<LengthValue>(&pct_json).unwrap(),
      pct
    );
  }
}
