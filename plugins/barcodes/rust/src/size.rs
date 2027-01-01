use serde::{Deserialize, Serialize};

/// A sheet of labels, in millimetres. [`roll`](Self::roll) makes one of a roll.
///
/// ```ignore
/// LabelSize {
///     name: "Shelf labels".into(),
///     columns: 2,
///     rows: 8,
///     width: 99.1,
///     height: 33.9,
///     top: 12.9,
///     left: 4.65,
///     column_gap: 2.5,
///     ..LabelSize::default()
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelSize {
    /// What the user chooses it by.
    pub name: String,
    /// The sheet's width, A4's by default.
    pub paper_width: f64,
    /// The sheet's height, A4's by default.
    pub paper_height: f64,
    /// How many labels are side by side.
    pub columns: u32,
    /// How many labels are one under the other.
    pub rows: u32,
    /// A label's width.
    pub width: f64,
    /// A label's height.
    pub height: f64,
    /// From the top edge of the sheet to the first label.
    pub top: f64,
    /// From the left edge of the sheet to the first label.
    pub left: f64,
    /// Between two labels side by side.
    pub column_gap: f64,
    /// Between two labels one under the other.
    pub row_gap: f64,
}

impl Default for LabelSize {
    fn default() -> Self {
        Self {
            name: String::new(),
            paper_width: 210.0,
            paper_height: 297.0,
            columns: 1,
            rows: 1,
            width: 0.0,
            height: 0.0,
            top: 0.0,
            left: 0.0,
            column_gap: 0.0,
            row_gap: 0.0,
        }
    }
}

impl LabelSize {
    /// 21 labels of 63.5 by 38.1 mm on A4.
    pub fn avery_l7160() -> Self {
        Self {
            name: "Avery L7160".into(),
            columns: 3,
            rows: 7,
            width: 63.5,
            height: 38.1,
            top: 15.15,
            left: 7.21,
            column_gap: 2.54,
            ..Self::default()
        }
    }

    /// 30 labels of 2⅝ by 1 inch on US Letter.
    pub fn avery_5160() -> Self {
        Self {
            name: "Avery 5160".into(),
            paper_width: 215.9,
            paper_height: 279.4,
            columns: 3,
            rows: 10,
            width: 66.8,
            height: 25.4,
            top: 12.7,
            left: 4.76,
            column_gap: 3.05,
            ..Self::default()
        }
    }

    /// A roll of labels of a width and a height in millimetres, each a page of its own.
    pub fn roll(width: impl Into<f64>, height: impl Into<f64>) -> Self {
        let (width, height) = (width.into(), height.into());
        Self {
            name: format!("{width} × {height} mm"),
            paper_width: width,
            paper_height: height,
            width,
            height,
            ..Self::default()
        }
    }

    pub(crate) fn problem(&self) -> Option<String> {
        let sizes = [self.paper_width, self.paper_height, self.width, self.height];
        let distances = [self.top, self.left, self.column_gap, self.row_gap];
        let is_drawn = sizes.iter().all(|size| *size > 0.0)
            && distances.iter().all(|distance| *distance >= 0.0)
            && self.columns > 0
            && self.rows > 0;
        if !is_drawn {
            return Some(
                "needs a label and a paper of some size, a column and a row, and no negative distance".to_owned(),
            );
        }
        // A tenth of a millimetre for the rounding of a template's inches.
        let across = self.left + f64::from(self.columns) * self.width + f64::from(self.columns - 1) * self.column_gap;
        let down = self.top + f64::from(self.rows) * self.height + f64::from(self.rows - 1) * self.row_gap;
        (across > self.paper_width + 0.1 || down > self.paper_height + 0.1).then(|| {
            format!(
                "doesn't fit on its paper of {} by {} mm",
                self.paper_width, self.paper_height
            )
        })
    }
}
