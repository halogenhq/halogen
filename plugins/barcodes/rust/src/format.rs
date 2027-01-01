use laravel::validation::{Field, Message, Rule, RuleError, ValidationRule};
use serde::{Deserialize, Serialize};

/// How a code is drawn, and so which characters it takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BarcodeFormat {
    /// Letters without accents, digits and signs, such as numbers of your own.
    #[default]
    #[serde(rename = "code_128")]
    Code128,
    /// 13 digits, as on most products in a shop.
    #[serde(rename = "ean_13")]
    Ean13,
    /// 8 digits, for a small package.
    #[serde(rename = "ean_8")]
    Ean8,
    /// 12 digits, as on products in North America.
    #[serde(rename = "upc_a")]
    UpcA,
    /// 8 digits, the short form of a UPC-A that has zeros.
    #[serde(rename = "upc_e")]
    UpcE,
    /// 14 digits, as on a box of products.
    #[serde(rename = "itf_14")]
    Itf14,
    /// Capital letters, digits, spaces and the signs `- . $ / + %`.
    #[serde(rename = "code_39")]
    Code39,
    /// Any text.
    #[serde(rename = "qr_code")]
    QrCode,
    /// Any text, for a small label.
    #[serde(rename = "data_matrix")]
    DataMatrix,
}

impl BarcodeFormat {
    fn digits(self) -> Option<usize> {
        match self {
            Self::Ean13 => Some(13),
            Self::Ean8 | Self::UpcE => Some(8),
            Self::UpcA => Some(12),
            Self::Itf14 => Some(14),
            Self::Code128 | Self::Code39 | Self::QrCode | Self::DataMatrix => None,
        }
    }

    /// Why the format can't hold `code`, as the template of a validation message.
    pub(crate) fn problem(self, code: &str) -> Option<&'static str> {
        if let Some(digits) = self.digits() {
            if code.len() != digits || !is_digits(code) {
                return Some("The :attribute field must be :count digits.");
            }
            let checked = match self {
                Self::UpcE if !code.starts_with(['0', '1']) => {
                    return Some("The :attribute field must start with 0 or 1.");
                }
                Self::UpcE => is_checked(&expanded(code)),
                _ => is_checked(code),
            };
            return (!checked)
                .then_some("The check digit of the :attribute field is wrong. Compare each digit with the code.");
        }
        let (is_held, problem) = match self {
            Self::Code128 => (
                code.chars().all(|character| matches!(character, ' '..='~')),
                "The :attribute field may hold only letters without accents, digits and signs.",
            ),
            Self::Code39 => (
                code.chars().all(
                    |character| matches!(character, '0'..='9' | 'A'..='Z' | ' ' | '-' | '.' | '$' | '/' | '+' | '%'),
                ),
                "The :attribute field may hold only capital letters, digits, spaces and the signs - . $ / + %.",
            ),
            Self::DataMatrix => (code.len() <= 1554, "The :attribute field is too long for its code."),
            _ => (code.len() <= 2331, "The :attribute field is too long for its code."),
        };
        (!is_held).then_some(problem)
    }
}

/// Requires a text that the format can hold, with its check digit, in an input of your own. [`Barcode::input`] has the
/// rule already:
///
/// ```ignore
/// Rule::custom(ValidBarcode(BarcodeFormat::Ean13))
/// ```
///
/// [`Barcode::input`]: crate::Barcode::input
#[derive(Clone, Copy, Debug)]
pub struct ValidBarcode(pub BarcodeFormat);

impl ValidationRule for ValidBarcode {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        // The type of a value that is no text is another rule's to refuse.
        let Some(problem) = field
            .value
            .and_then(|value| value.as_str())
            .and_then(|code| self.0.problem(code))
        else {
            return Ok(());
        };
        let digits = self.0.digits().unwrap_or_default();
        Err(field.reject(Message::new(problem).with("count", digits.to_string())))
    }
}

impl From<ValidBarcode> for Rule {
    fn from(rule: ValidBarcode) -> Self {
        Self::custom(rule)
    }
}

pub(crate) fn is_digits(code: &str) -> bool {
    code.bytes().all(|byte| byte.is_ascii_digit())
}

// Whether the last digit is the one that GS1's rule gives for the others: every second digit from it counts three
// times.
fn is_checked(digits: &str) -> bool {
    let sum: u32 = digits
        .bytes()
        .rev()
        .enumerate()
        .map(|(at, digit)| u32::from(digit - b'0') * if at % 2 == 1 { 3 } else { 1 })
        .sum();
    sum.is_multiple_of(10)
}

// The UPC-A of a UPC-E, which leaves out four or five zeros and has the check digit of the long one.
fn expanded(code: &str) -> String {
    let (system, digits, check) = (&code[..1], &code[1..7], &code[7..]);
    let (start, last) = digits.split_at(5);
    let middle = match last {
        "0" | "1" | "2" => format!("{}{last}0000{}", &start[..2], &start[2..]),
        "3" => format!("{}00000{}", &start[..3], &start[3..]),
        "4" => format!("{}00000{}", &start[..4], &start[4..]),
        _ => format!("{start}0000{last}"),
    };
    format!("{system}{middle}{check}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHECK: &str = "The check digit of the :attribute field is wrong. Compare each digit with the code.";
    const DIGITS: &str = "The :attribute field must be :count digits.";
    const LONG: &str = "The :attribute field is too long for its code.";

    #[test]
    fn a_format_takes_its_own_codes() {
        for (format, code, problem) in [
            (BarcodeFormat::Ean13, "4006381333931", None),
            (BarcodeFormat::Ean13, "4006381333932", Some(CHECK)),
            (BarcodeFormat::Ean13, "400638133393", Some(DIGITS)),
            (BarcodeFormat::Ean13, "400638133393x", Some(DIGITS)),
            (BarcodeFormat::Ean13, "40063813339é", Some(DIGITS)),
            (BarcodeFormat::Ean8, "96385074", None),
            (BarcodeFormat::Ean8, "96385075", Some(CHECK)),
            (BarcodeFormat::UpcA, "036000291452", None),
            (BarcodeFormat::UpcA, "036000291453", Some(CHECK)),
            (BarcodeFormat::UpcE, "01234565", None),
            (BarcodeFormat::UpcE, "04252614", None),
            (BarcodeFormat::UpcE, "01234566", Some(CHECK)),
            (
                BarcodeFormat::UpcE,
                "21234565",
                Some("The :attribute field must start with 0 or 1."),
            ),
            (BarcodeFormat::Itf14, "15400141288763", None),
            (BarcodeFormat::Itf14, "15400141288764", Some(CHECK)),
            (BarcodeFormat::Code128, "PN-204 / a", None),
            (
                BarcodeFormat::Code128,
                "Café",
                Some("The :attribute field may hold only letters without accents, digits and signs."),
            ),
            (BarcodeFormat::Code39, "PN-204 $", None),
            (
                BarcodeFormat::Code39,
                "pn-204",
                Some("The :attribute field may hold only capital letters, digits, spaces and the signs - . $ / + %."),
            ),
            (BarcodeFormat::QrCode, "a".repeat(2331).as_str(), None),
            (BarcodeFormat::QrCode, "a".repeat(2332).as_str(), Some(LONG)),
            (BarcodeFormat::DataMatrix, "Tiếng Việt", None),
            (BarcodeFormat::DataMatrix, "a".repeat(1555).as_str(), Some(LONG)),
        ] {
            assert_eq!(format.problem(code), problem, "{format:?} takes {code:.20}");
        }
    }

    #[test]
    fn a_short_code_opens_to_the_long_one() {
        for (short, long) in [
            ("01234505", "012000003455"),
            ("01234531", "012300000451"),
            ("01234547", "012340000057"),
            ("01234565", "012345000065"),
        ] {
            assert_eq!(expanded(short), long);
        }
    }
}
