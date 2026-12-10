use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::ColumnSpan;

/// One of Tailwind's container sizes, from which a [`Responsive`] value holds in the space that the
/// component's container gives it, whatever the window's width: a section in a modal and the same
/// section on a page each lay out by their own width.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub enum ContainerSize {
    /// `@xs`, 20rem.
    #[serde(rename = "xs")]
    Xs,
    /// `@sm`, 24rem.
    #[serde(rename = "sm")]
    Sm,
    /// `@md`, 28rem.
    #[serde(rename = "md")]
    Md,
    /// `@lg`, 32rem.
    #[serde(rename = "lg")]
    Lg,
    /// `@xl`, 36rem.
    #[serde(rename = "xl")]
    Xl,
    /// `@2xl`, 42rem.
    #[serde(rename = "2xl")]
    Xl2,
    /// `@3xl`, 48rem.
    #[serde(rename = "3xl")]
    Xl3,
    /// `@4xl`, 56rem.
    #[serde(rename = "4xl")]
    Xl4,
    /// `@5xl`, 64rem.
    #[serde(rename = "5xl")]
    Xl5,
    /// `@6xl`, 72rem.
    #[serde(rename = "6xl")]
    Xl6,
    /// `@7xl`, 80rem.
    #[serde(rename = "7xl")]
    Xl7,
}

impl ContainerSize {
    /// Every size, from the narrowest.
    pub const ALL: [Self; 11] = [
        Self::Xs,
        Self::Sm,
        Self::Md,
        Self::Lg,
        Self::Xl,
        Self::Xl2,
        Self::Xl3,
        Self::Xl4,
        Self::Xl5,
        Self::Xl6,
        Self::Xl7,
    ];

    /// The container's width from which the size holds, in rem.
    pub const fn rem(self) -> u8 {
        match self {
            Self::Xs => 20,
            Self::Sm => 24,
            Self::Md => 28,
            Self::Lg => 32,
            Self::Xl => 36,
            Self::Xl2 => 42,
            Self::Xl3 => 48,
            Self::Xl4 => 56,
            Self::Xl5 => 64,
            Self::Xl6 => 72,
            Self::Xl7 => 80,
        }
    }
}

/// A value that follows the width of the component's container: `Responsive::new(1).at(ContainerSize::Md,
/// 2)` holds 1 in a container narrower than 28rem and 2 from there up. Each value holds from its size up,
/// until a wider size sets another, and the value of [`new`](Self::new) holds below the first size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS), ts(optional_fields))]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
pub struct Responsive<T> {
    /// The value below the first size that sets one, and at every size when none does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    default: Option<T>,
    /// The value from `xs` (20rem) up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    xs: Option<T>,
    /// The value from `sm` (24rem) up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sm: Option<T>,
    /// The value from `md` (28rem) up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    md: Option<T>,
    /// The value from `lg` (32rem) up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lg: Option<T>,
    /// The value from `xl` (36rem) up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    xl: Option<T>,
    /// The value from `2xl` (42rem) up.
    #[serde(default, rename = "2xl", skip_serializing_if = "Option::is_none")]
    xl2: Option<T>,
    /// The value from `3xl` (48rem) up.
    #[serde(default, rename = "3xl", skip_serializing_if = "Option::is_none")]
    xl3: Option<T>,
    /// The value from `4xl` (56rem) up.
    #[serde(default, rename = "4xl", skip_serializing_if = "Option::is_none")]
    xl4: Option<T>,
    /// The value from `5xl` (64rem) up.
    #[serde(default, rename = "5xl", skip_serializing_if = "Option::is_none")]
    xl5: Option<T>,
    /// The value from `6xl` (72rem) up.
    #[serde(default, rename = "6xl", skip_serializing_if = "Option::is_none")]
    xl6: Option<T>,
    /// The value from `7xl` (80rem) up.
    #[serde(default, rename = "7xl", skip_serializing_if = "Option::is_none")]
    xl7: Option<T>,
}

impl<T> Responsive<T> {
    /// `value` below the first size that [`at`](Self::at) sets.
    pub fn new(value: T) -> Self {
        Self {
            default: Some(value),
            ..Self::default()
        }
    }

    /// `value` at every size.
    pub fn all(value: T) -> Self {
        Self::new(value)
    }

    /// `value` from `size` up, until a wider size sets another.
    pub fn at(mut self, size: ContainerSize, value: T) -> Self {
        *self.slot(Some(size)) = Some(value);
        self
    }

    /// The value set at `size`, or below every size for `None`, and not one that holds there from a
    /// narrower size.
    pub fn get(&self, size: Option<ContainerSize>) -> Option<&T> {
        match size {
            None => self.default.as_ref(),
            Some(ContainerSize::Xs) => self.xs.as_ref(),
            Some(ContainerSize::Sm) => self.sm.as_ref(),
            Some(ContainerSize::Md) => self.md.as_ref(),
            Some(ContainerSize::Lg) => self.lg.as_ref(),
            Some(ContainerSize::Xl) => self.xl.as_ref(),
            Some(ContainerSize::Xl2) => self.xl2.as_ref(),
            Some(ContainerSize::Xl3) => self.xl3.as_ref(),
            Some(ContainerSize::Xl4) => self.xl4.as_ref(),
            Some(ContainerSize::Xl5) => self.xl5.as_ref(),
            Some(ContainerSize::Xl6) => self.xl6.as_ref(),
            Some(ContainerSize::Xl7) => self.xl7.as_ref(),
        }
    }

    fn slot(&mut self, size: Option<ContainerSize>) -> &mut Option<T> {
        match size {
            None => &mut self.default,
            Some(ContainerSize::Xs) => &mut self.xs,
            Some(ContainerSize::Sm) => &mut self.sm,
            Some(ContainerSize::Md) => &mut self.md,
            Some(ContainerSize::Lg) => &mut self.lg,
            Some(ContainerSize::Xl) => &mut self.xl,
            Some(ContainerSize::Xl2) => &mut self.xl2,
            Some(ContainerSize::Xl3) => &mut self.xl3,
            Some(ContainerSize::Xl4) => &mut self.xl4,
            Some(ContainerSize::Xl5) => &mut self.xl5,
            Some(ContainerSize::Xl6) => &mut self.xl6,
            Some(ContainerSize::Xl7) => &mut self.xl7,
        }
    }

    /// Whether no size sets a value.
    pub fn is_empty(&self) -> bool {
        self.default.is_none()
            && ContainerSize::ALL
                .into_iter()
                .all(|size| self.get(Some(size)).is_none())
    }

    /// The values that `f` makes of these, at the same sizes.
    pub fn map<U>(mut self, mut f: impl FnMut(T) -> U) -> Responsive<U> {
        let mut mapped = Responsive::default();
        for size in std::iter::once(None).chain(ContainerSize::ALL.map(Some)) {
            *mapped.slot(size) = self.slot(size).take().map(&mut f);
        }
        mapped
    }
}

impl<T> Default for Responsive<T> {
    fn default() -> Self {
        Self {
            default: None,
            xs: None,
            sm: None,
            md: None,
            lg: None,
            xl: None,
            xl2: None,
            xl3: None,
            xl4: None,
            xl5: None,
            xl6: None,
            xl7: None,
        }
    }
}

/// `value` at every size.
impl<T> From<T> for Responsive<T> {
    fn from(value: T) -> Self {
        Self::all(value)
    }
}

/// Spans that many columns at every size, or the grid's every column where it has fewer.
impl From<u8> for Responsive<ColumnSpan> {
    fn from(columns: u8) -> Self {
        Self::all(ColumnSpan::Columns(columns))
    }
}

/// Spans as many columns as each size's number.
impl From<Responsive<u8>> for Responsive<ColumnSpan> {
    fn from(columns: Responsive<u8>) -> Self {
        columns.map(ColumnSpan::Columns)
    }
}

/// The narrowest a column of a bare [`Columns`] number gets, in rem.
pub const COLUMN_FLOOR_REM: u8 = 14;

/// The columns of a grid: a bare number, as in `columns(3)`, or a [`Responsive`] number of them.
///
/// A bare `n` gives as many of its `n` columns as keep at least 14rem each in the grid's container:
/// one below `md` (28rem), two from `md`, three from `2xl` (42rem), four from `4xl` (56rem), five from
/// `6xl` (72rem), and six or more from `7xl` (80rem). A grid that wants other steps sets them with
/// `Responsive`, as in `Responsive::new(1).at(ContainerSize::Sm, 2)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Columns(Responsive<u8>);

impl Columns {
    /// The columns at each size, each at least one.
    pub fn into_responsive(self) -> Responsive<u8> {
        self.0
    }
}

impl From<u8> for Columns {
    fn from(columns: u8) -> Self {
        let columns = columns.max(1);
        let mut steps = Responsive::new(1);
        let mut shown = 1;
        for size in ContainerSize::ALL {
            let fits = (size.rem() / COLUMN_FLOOR_REM).min(columns);
            let fits = if size == ContainerSize::Xl7 { columns } else { fits };
            if fits > shown {
                steps = steps.at(size, fits);
                shown = fits;
            }
        }
        Self(steps)
    }
}

impl From<Responsive<u8>> for Columns {
    fn from(columns: Responsive<u8>) -> Self {
        Self(columns.map(|columns| columns.max(1)))
    }
}

impl From<Columns> for Responsive<u8> {
    fn from(columns: Columns) -> Self {
        columns.0
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn columns(n: u8) -> serde_json::Value {
        serde_json::to_value(Columns::from(n).into_responsive()).unwrap()
    }

    #[test]
    fn serializes_the_sizes_it_sets_under_their_tailwind_names() {
        let columns = Responsive::new(1).at(ContainerSize::Md, 2).at(ContainerSize::Xl4, 4);
        let json = json!({ "default": 1, "md": 2, "4xl": 4 });
        assert_eq!(serde_json::to_value(columns).unwrap(), json);
        assert_eq!(serde_json::from_value::<Responsive<u8>>(json).unwrap(), columns);
        assert!(Responsive::<u8>::default().is_empty());
        assert!(!columns.is_empty());
        assert!(
            Responsive::<u8>::default()
                .at(ContainerSize::Xl7, 1)
                .get(Some(ContainerSize::Xl7))
                == Some(&1)
        );
        assert_eq!(
            serde_json::to_value(Responsive::all(ColumnSpan::Full)).unwrap(),
            json!({ "default": "full" })
        );
        let every: Vec<_> = ContainerSize::ALL
            .map(|size| serde_json::to_value(size).unwrap())
            .into();
        assert_eq!(
            every,
            ["xs", "sm", "md", "lg", "xl", "2xl", "3xl", "4xl", "5xl", "6xl", "7xl"].map(|name| json!(name))
        );
    }

    #[test]
    fn a_bare_number_of_columns_keeps_fourteen_rem_for_each() {
        assert_eq!(columns(0), json!({ "default": 1 }));
        assert_eq!(columns(1), json!({ "default": 1 }));
        assert_eq!(columns(2), json!({ "default": 1, "md": 2 }));
        assert_eq!(columns(3), json!({ "default": 1, "md": 2, "2xl": 3 }));
        assert_eq!(columns(4), json!({ "default": 1, "md": 2, "2xl": 3, "4xl": 4 }));
        assert_eq!(
            columns(5),
            json!({ "default": 1, "md": 2, "2xl": 3, "4xl": 4, "6xl": 5 })
        );
        assert_eq!(
            columns(8),
            json!({ "default": 1, "md": 2, "2xl": 3, "4xl": 4, "6xl": 5, "7xl": 8 })
        );
        for n in 1..=12 {
            let steps = Columns::from(n).into_responsive();
            for size in ContainerSize::ALL {
                if let Some(&shown) = steps.get(Some(size)) {
                    assert!(
                        size == ContainerSize::Xl7
                            || u16::from(shown) * u16::from(COLUMN_FLOOR_REM) <= u16::from(size.rem()),
                        "{n} columns show {shown} at {size:?}, narrower than 14rem each"
                    );
                }
            }
        }
    }

    #[test]
    fn written_steps_stay_as_written_with_at_least_one_column() {
        let steps = Responsive::new(0).at(ContainerSize::Sm, 3);
        assert_eq!(
            serde_json::to_value(Columns::from(steps).into_responsive()).unwrap(),
            json!({ "default": 1, "sm": 3 })
        );
    }

    #[test]
    fn a_bare_span_or_value_holds_at_every_size() {
        assert_eq!(
            serde_json::to_value(Responsive::<ColumnSpan>::from(2)).unwrap(),
            json!({ "default": 2 })
        );
        assert_eq!(
            serde_json::to_value(Responsive::<u8>::from(3)).unwrap(),
            json!({ "default": 3 })
        );
        let spans = Responsive::<ColumnSpan>::from(Responsive::default().at(ContainerSize::Md, 2));
        assert_eq!(serde_json::to_value(spans).unwrap(), json!({ "md": 2 }));
    }
}
