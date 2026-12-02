use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::ColumnSpan;

/// A value that follows the width of the screen. Each value holds from its breakpoint up, until the
/// next one sets another: `default` below `sm`, then Tailwind's `sm` (40rem), `md` (48rem), `lg`
/// (64rem) and `xl` (80rem).
///
/// A plain value converts into one that holds from `sm` up, which is how a grid of `columns(3)`
/// keeps one column on phones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS), ts(optional_fields))]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
pub struct Breakpoints<T> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sm: Option<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub md: Option<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lg: Option<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xl: Option<T>,
}

/// One of Tailwind's breakpoints, from which something holds: `sm` (40rem), `md` (48rem), `lg`
/// (64rem) or `xl` (80rem).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum Breakpoint {
    Sm,
    Md,
    Lg,
    Xl,
}

impl<T> Breakpoints<T> {
    /// `value` on every screen.
    pub fn all(value: T) -> Self {
        Self {
            default: Some(value),
            ..Self::default()
        }
    }

    /// Whether no breakpoint sets a value.
    pub fn is_empty(&self) -> bool {
        [&self.default, &self.sm, &self.md, &self.lg, &self.xl]
            .iter()
            .all(|value| value.is_none())
    }

    /// The values that `f` makes of these, at the same breakpoints.
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> Breakpoints<U> {
        Breakpoints {
            default: self.default.map(&mut f),
            sm: self.sm.map(&mut f),
            md: self.md.map(&mut f),
            lg: self.lg.map(&mut f),
            xl: self.xl.map(&mut f),
        }
    }
}

impl<T> Default for Breakpoints<T> {
    fn default() -> Self {
        Self {
            default: None,
            sm: None,
            md: None,
            lg: None,
            xl: None,
        }
    }
}

impl<T> From<T> for Breakpoints<T> {
    fn from(value: T) -> Self {
        Self {
            sm: Some(value),
            ..Self::default()
        }
    }
}

impl From<u8> for Breakpoints<ColumnSpan> {
    fn from(columns: u8) -> Self {
        ColumnSpan::Columns(columns).into()
    }
}

/// Spans as many columns as each breakpoint's number.
impl From<Breakpoints<u8>> for Breakpoints<ColumnSpan> {
    fn from(columns: Breakpoints<u8>) -> Self {
        columns.map(ColumnSpan::Columns)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn serializes_the_breakpoints_it_sets() {
        let columns = Breakpoints {
            default: Some(1),
            md: Some(2),
            ..Breakpoints::default()
        };
        assert_eq!(serde_json::to_value(columns).unwrap(), json!({ "default": 1, "md": 2 }));
        assert_eq!(
            serde_json::from_value::<Breakpoints<u8>>(json!({ "default": 1, "md": 2 })).unwrap(),
            columns
        );
        assert!(Breakpoints::<u8>::default().is_empty());
        assert!(!columns.is_empty());
        assert_eq!(
            serde_json::to_value(Breakpoints::all(ColumnSpan::Full)).unwrap(),
            json!({ "default": "full" })
        );
    }

    #[test]
    fn a_plain_value_holds_from_sm_up() {
        assert_eq!(
            serde_json::to_value(Breakpoints::<u8>::from(3)).unwrap(),
            json!({ "sm": 3 })
        );
        assert_eq!(
            serde_json::to_value(Breakpoints::<ColumnSpan>::from(2)).unwrap(),
            json!({ "sm": 2 })
        );
        let spans = Breakpoints::<ColumnSpan>::from(Breakpoints {
            md: Some(2),
            xl: Some(3),
            ..Breakpoints::default()
        });
        assert_eq!(serde_json::to_value(spans).unwrap(), json!({ "md": 2, "xl": 3 }));
        assert_eq!(
            serde_json::to_value(Breakpoints::from(ColumnSpan::Full)).unwrap(),
            json!({ "sm": "full" })
        );
    }
}
