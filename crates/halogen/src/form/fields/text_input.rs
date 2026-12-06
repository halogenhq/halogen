use std::marker::PhantomData;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use laravel::numeric::Decimal;
use laravel::validation::Rule;
use serde_json::{Number, Value};

use crate::form::rules::text_rules;
use crate::form::{Field, FormValue, RuleKind, derived, field, trimmed};
use crate::model_column::{ModelColumn, Numeric, Text, TextInputValue};
use crate::schema::{self, Icon, InputMode, TextInputType};

/// A single-line input, bound to a text, password hash, number, `Decimal` or IP address column (see
/// [`TextInputValue`]).
///
/// A number column asks for a number, and checks for one: an integer column for a whole one. The
/// browser sends its value as a JSON number, or as text past what a JavaScript number holds exactly,
/// and an empty input as `null`. Its bounds and step are written in the column's own number type:
/// `.min_value(0)` on an `i32` column, `.min_value(0.0)` on an `f64` one.
///
/// A `Decimal` column asks for text that reads as a number, which the browser sends as it was typed,
/// so that no float rounds its digits. Its bounds and step are written as `f64`, such as
/// `.min_value(0.01)`. An IP address column requires an address of its own kind: an `IpAddr` either,
/// an `Ipv4Addr` or `Ipv6Addr` that one.
///
/// A `PasswordHash` column is masked, and its input starts blank: the form sends the plaintext, and
/// the column's setter hashes it.
///
/// `S` is whether the input is [`Masked`], which [`password`](Self::password) makes it and which
/// [`revealable`](TextInput::revealable) needs.
pub struct TextInput<M, V, S = Unmasked> {
    field: Field,
    input_type: Option<TextInputType>,
    masked: bool,
    number: Option<NumberRule>,
    is_revealable: bool,
    autocomplete: Option<String>,
    min_value: Option<Number>,
    max_value: Option<Number>,
    step: Option<Number>,
    prefix: Option<String>,
    suffix: Option<String>,
    prefix_icon: Option<Icon>,
    suffix_icon: Option<Icon>,
    model: PhantomData<fn() -> M>,
    value: PhantomData<fn() -> (V, S)>,
}

/// A [`TextInput`] that shows what is typed.
#[derive(Debug)]
pub enum Unmasked {}

/// A [`TextInput`] made a password with [`password`](TextInput::password).
#[derive(Debug)]
pub enum Masked {}

/// The rule that checks the input is a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NumberRule {
    Decimal,
    Integer,
}

/// Filament's pattern for a phone number.
const TEL: &str = r"^[+]*[(]{0,1}[0-9]{1,4}[)]{0,1}[-\s\./0-9]*$";

impl<M, V> TextInput<M, V> {
    /// A text input that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        C::Value: TextInputValue,
    {
        let mut input = Self::with_field(Field::of(&column, V::NULLABLE));
        input.field.set_trims();
        if V::PASSWORD {
            input.masked = true;
            input.field.set_password();
        }
        if V::NUMBER {
            input.input_type = Some(TextInputType::Number);
            input = if V::INTEGER { input.integer() } else { input.numeric() };
        }
        // A decimal stays text that reads as a number, so that a float never rounds its digits.
        if V::DECIMAL {
            input = input.numeric();
        }
        if let Some(rule) = V::IP {
            input.field.rules_mut().add(RuleKind::Ip, rule);
        }
        input
    }

    fn with_field(field: Field) -> Self {
        Self {
            field,
            input_type: None,
            masked: false,
            number: None,
            is_revealable: false,
            autocomplete: None,
            min_value: None,
            max_value: None,
            step: None,
            prefix: None,
            suffix: None,
            prefix_icon: None,
            suffix_icon: None,
            model: PhantomData,
            value: PhantomData,
        }
    }
}

impl<M, V> TextInput<M, V, Unmasked> {
    /// Masks the input, and never fills it with the record's value. A blank password isn't written,
    /// so leaving it empty on the edit page keeps the current one.
    pub fn password(mut self) -> TextInput<M, V, Masked>
    where
        V: Text,
    {
        self.field.set_password();
        TextInput {
            field: self.field,
            input_type: self.input_type,
            masked: true,
            number: self.number,
            is_revealable: self.is_revealable,
            autocomplete: self.autocomplete,
            min_value: self.min_value,
            max_value: self.max_value,
            step: self.step,
            prefix: self.prefix,
            suffix: self.suffix,
            prefix_icon: self.prefix_icon,
            suffix_icon: self.suffix_icon,
            model: PhantomData,
            value: PhantomData,
        }
    }
}

impl<M, V> TextInput<M, V, Masked> {
    /// Adds a button that shows and hides the typed password.
    pub fn revealable(mut self) -> Self {
        self.is_revealable = true;
        self
    }
}

impl<M, V, S> TextInput<M, V, S> {
    /// What the browser may fill the input with: an `autocomplete` token, such as `username` for a
    /// login or `current-password` for the password that a login checks. A password otherwise asks
    /// for a `new-password`.
    pub fn autocomplete(mut self, token: impl Into<String>) -> Self {
        self.autocomplete = Some(token.into());
        self
    }

    /// Requires an email address, and asks the browser for one.
    pub fn email(mut self) -> Self
    where
        V: Text,
    {
        self.input_type = Some(TextInputType::Email);
        self.field.rules_mut().add(RuleKind::Email, Rule::email());
        self
    }

    /// Requires a number, and shows a keyboard for one. A number column always does; text keeps the
    /// number as it was typed.
    pub fn numeric(mut self) -> Self {
        if self.number.is_none() {
            self.number = Some(NumberRule::Decimal);
            self.field.rules_mut().numeric();
        }
        self
    }

    /// Requires a whole number, and shows a keyboard for one, as an integer column always does. A
    /// number input then steps by 1.
    pub fn integer(mut self) -> Self {
        if self.number != Some(NumberRule::Integer) {
            self.number = Some(NumberRule::Integer);
            self.field.rules_mut().integer();
        }
        self
    }

    /// Requires a phone number, and shows a keyboard for one.
    pub fn tel(mut self) -> Self
    where
        V: Text,
    {
        let rules = self.field.rules_mut();
        rules.input_mode(InputMode::Tel);
        rules.add(RuleKind::Regex, Rule::regex(TEL).expect("the phone pattern is valid"));
        self
    }

    /// Requires an `http` or `https` URL, and shows a keyboard for one.
    pub fn url(mut self) -> Self
    where
        V: Text,
    {
        let rules = self.field.rules_mut();
        rules.input_mode(InputMode::Url);
        rules.add(RuleKind::Url, Rule::url(["http", "https"]));
        self
    }

    /// Requires a number of at least `min`.
    pub fn min_value(mut self, min: V::Number) -> Self
    where
        V: Numeric,
    {
        self.min_value = json_number(min);
        self.field.rules_mut().add(RuleKind::MinValue, Rule::min_value(min));
        self
    }

    /// Requires a number of at most `max`.
    pub fn max_value(mut self, max: V::Number) -> Self
    where
        V: Numeric,
    {
        self.max_value = json_number(max);
        self.field.rules_mut().add(RuleKind::MaxValue, Rule::max_value(max));
        self
    }

    /// Requires a multiple of `divisor`, which the input's arrows then step by unless
    /// [`step`](Self::step) sets another interval.
    pub fn multiple_of(mut self, divisor: V::Number) -> Self
    where
        V: Numeric,
    {
        if self.step.is_none() {
            self.step = json_number(divisor);
        }
        self.field
            .rules_mut()
            .add(RuleKind::MultipleOf, Rule::multiple_of(divisor));
        self
    }

    /// Requires a number greater than `column`'s field's, as in
    /// `TextInput::new(Product::price).gt(Product::cost)`.
    pub fn gt<C>(mut self, column: C) -> Self
    where
        V: Numeric,
        C: ModelColumn<M>,
        C::Value: Numeric,
    {
        self.field.rules_mut().add(RuleKind::Gt, Rule::gt(column.name()));
        self
    }

    /// Requires a number greater than or equal to `column`'s field's.
    pub fn gte<C>(mut self, column: C) -> Self
    where
        V: Numeric,
        C: ModelColumn<M>,
        C::Value: Numeric,
    {
        self.field.rules_mut().add(RuleKind::Gte, Rule::gte(column.name()));
        self
    }

    /// Requires a number less than `column`'s field's.
    pub fn lt<C>(mut self, column: C) -> Self
    where
        V: Numeric,
        C: ModelColumn<M>,
        C::Value: Numeric,
    {
        self.field.rules_mut().add(RuleKind::Lt, Rule::lt(column.name()));
        self
    }

    /// Requires a number less than or equal to `column`'s field's.
    pub fn lte<C>(mut self, column: C) -> Self
    where
        V: Numeric,
        C: ModelColumn<M>,
        C::Value: Numeric,
    {
        self.field.rules_mut().add(RuleKind::Lte, Rule::lte(column.name()));
        self
    }

    /// Sets the interval that the input's arrows step by, such as `0.01` for money. Only the browser
    /// checks it: [`multiple_of`](Self::multiple_of) checks it on the server too.
    pub fn step(mut self, step: V::Number) -> Self
    where
        V: Numeric,
    {
        self.step = json_number(step);
        self
    }

    /// Shows text before the input, such as `https://` or a currency sign. It isn't part of the value.
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Shows text after the input, such as a unit. It isn't part of the value.
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Shows an icon before the input, after the [`prefix`](Self::prefix).
    pub fn prefix_icon(mut self, icon: Icon) -> Self {
        self.prefix_icon = Some(icon);
        self
    }

    /// Shows an icon after the input, before the [`suffix`](Self::suffix).
    pub fn suffix_icon(mut self, icon: Icon) -> Self {
        self.suffix_icon = Some(icon);
        self
    }

    /// Sets the value the create page starts with, which a create also writes when the input leaves
    /// the field out: text, or a number in the column's number type. A required column needs one,
    /// unless the field is required on create.
    pub fn default(mut self, value: impl TextInputDefault<V>) -> Self {
        self.field.set_default(value.into_value());
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(|user: &User| user.name.clone())`. A create also writes it when the input leaves
    /// the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens.
    pub fn default_with<U, D>(mut self, default: impl Fn(&U) -> D + Send + Sync + 'static) -> Self
    where
        U: Send + Sync + 'static,
        D: TextInputDefault<V>,
    {
        self.field.set_default_with(default, |value| Some(value.into_value()));
        self
    }

    fn to_builtin(&self) -> schema::TextInput {
        let rules = self.field.field_rules();
        schema::TextInput {
            field: self.field.base(),
            // A masked input stays a password whatever else it asks for, so that the record's value
            // never fills it.
            input_type: if self.masked {
                Some(TextInputType::Password)
            } else {
                self.input_type
            },
            revealable: self.is_revealable,
            autocomplete: self.autocomplete.clone(),
            nullable: self.field.is_nullable(),
            max_length: rules.max_length_hint(),
            min_length: rules.min_length_hint(),
            pattern: rules.pattern_hint(),
            input_mode: rules.input_mode_hint(),
            min_value: self.min_value.clone(),
            max_value: self.max_value.clone(),
            step: self.step.clone(),
            prefix: self.prefix.clone(),
            suffix: self.suffix.clone(),
            prefix_icon: self.prefix_icon,
            suffix_icon: self.suffix_icon,
        }
    }
}

field!(TextInput<V, S>);
derived!(TextInput<V, S>);
trimmed!(TextInput<V, S>);
super::affix_actions!(TextInput<V, S>);
text_rules!(TextInput<V, S> where V: Text);

/// A value that [`TextInput::default`] takes for a column of type `V`: text for a text column, and
/// the column's number type for a number column.
#[diagnostic::on_unimplemented(
    message = "a text input of a `{V}` column can't start with a `{Self}`",
    label = "this isn't a value of the column",
    note = "a text column starts with text, and a number column with a number of its own type, such as `5` for an `i32` column or `0.5` for an `f64` one"
)]
pub trait TextInputDefault<V> {
    /// The default as JSON.
    fn into_value(self) -> Value;
}

impl<T: Into<String>> TextInputDefault<String> for T {
    fn into_value(self) -> Value {
        Value::String(self.into())
    }
}

impl<T: Into<String>> TextInputDefault<Option<String>> for T {
    fn into_value(self) -> Value {
        Value::String(self.into())
    }
}

/// Defaults sent as the browser receives the column's values: a number, as text past what a
/// JavaScript number holds exactly, a `Decimal`'s exact digits, or an IP address.
macro_rules! value_defaults {
    ($($ty:ty),*) => {
        $(
            impl TextInputDefault<$ty> for $ty {
                fn into_value(self) -> Value {
                    <$ty as FormValue>::encode(self)
                }
            }

            impl TextInputDefault<Option<$ty>> for $ty {
                fn into_value(self) -> Value {
                    <$ty as FormValue>::encode(self)
                }
            }
        )*
    };
}

value_defaults!(
    i8, i16, i32, i64, u8, u16, u32, u64, usize, f32, f64, Decimal, IpAddr, Ipv4Addr, Ipv6Addr
);

/// A NaN or infinite float has no JSON number, so it gives no hint.
fn json_number(value: impl Into<Value>) -> Option<Number> {
    match value.into() {
        Value::Number(number) => Some(number),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use serde_json::json;

    use super::*;
    use crate::form::{Form, FormComponent, Operation};
    use crate::model_column::fixtures::Post;

    fn schema<V: 'static, S: 'static>(input: TextInput<Post, V, S>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&input)).unwrap()
    }

    fn rules<V, S>(input: TextInput<Post, V, S>) -> Vec<String> {
        input.field.rules().iter().map(|rule| format!("{rule:?}")).collect()
    }

    /// Whether `form` accepts `value` for `name`, as validation without database rules runs at once.
    fn accepts(form: &Form<Post>, name: &str, value: Value) -> bool {
        let Value::Object(input) = json!({ name: value }) else {
            unreachable!()
        };
        let mut future = pin!(form.validate(Operation::Edit, input, None, |_| Rule::required()));
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(result) => result.is_ok(),
            Poll::Pending => unreachable!("validation without database rules never waits"),
        }
    }

    #[test]
    fn variants_set_the_input_type_or_keyboard() {
        assert_eq!(schema(TextInput::new(Post::TITLE).email())["type"], json!("email"));
        assert_eq!(
            schema(TextInput::new(Post::TITLE).password())["type"],
            json!("password")
        );
        let tel = schema(TextInput::new(Post::TITLE).tel());
        assert_eq!((tel.get("type"), &tel["inputMode"]), (None, &json!("tel")));
        let url = schema(TextInput::new(Post::BODY).url());
        assert_eq!((url.get("type"), &url["inputMode"]), (None, &json!("url")));
    }

    #[test]
    fn variants_validate_what_they_ask_for() {
        let debug = |rule: Rule| format!("{rule:?}");
        assert_eq!(rules(TextInput::new(Post::TITLE).email()), [debug(Rule::email())]);
        assert_eq!(
            rules(TextInput::new(Post::TITLE).url()),
            [debug(Rule::url(["http", "https"]))]
        );
        assert_eq!(
            rules(TextInput::new(Post::TITLE).tel()),
            [debug(Rule::regex(TEL).unwrap())]
        );
        assert!(rules(TextInput::new(Post::SECRET).password()).is_empty());
        assert_eq!(rules(TextInput::new(Post::TITLE).numeric().numeric()).len(), 1);
    }

    #[test]
    fn length_limits_are_hinted_to_the_browser() {
        let title = schema(TextInput::new(Post::TITLE).max_length(255).min_length(3));
        assert_eq!((&title["maxLength"], &title["minLength"]), (&json!(255), &json!(3)));
        assert_eq!(title.get("nullable"), None);
        assert_eq!(schema(TextInput::new(Post::BODY))["nullable"], json!(true));
    }

    #[test]
    fn affixes_are_shown_around_the_input() {
        let url = schema(TextInput::new(Post::TITLE).url().prefix("https://").suffix(".com"));
        assert_eq!((&url["prefix"], &url["suffix"]), (&json!("https://"), &json!(".com")));
        let plain = schema(TextInput::new(Post::TITLE));
        assert_eq!((plain.get("prefix"), plain.get("suffix")), (None, None));
        assert!(rules(TextInput::new(Post::TITLE).prefix("$")).is_empty());
    }

    #[test]
    fn a_password_hash_is_masked_and_can_be_revealed() {
        let secret = schema(TextInput::new(Post::SECRET));
        assert_eq!((&secret["type"], secret.get("revealable")), (&json!("password"), None));
        assert_eq!(schema(TextInput::new(Post::SECRET).email())["type"], json!("password"));
        let revealable = schema(TextInput::new(Post::SECRET).password().revealable().min_length(8));
        assert_eq!(
            (&revealable["type"], &revealable["revealable"], &revealable["minLength"]),
            (&json!("password"), &json!(true), &json!(8))
        );

        // Like a password on any text column, a blank one isn't written.
        let form = Form::<Post>::new().components((TextInput::new(Post::SECRET),));
        let input = |value: Value| [("secret".to_owned(), value)].into_iter().collect();
        assert!(
            form.dehydrate(Operation::Edit, input(json!(" ")), None)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            form.dehydrate(Operation::Edit, input(json!("hunter22")), None).unwrap()["secret"],
            json!("hunter22")
        );
    }

    #[test]
    fn a_number_column_asks_for_a_number_of_its_type() {
        let views = schema(TextInput::new(Post::VIEWS));
        assert_eq!(
            views,
            json!({
                "component": "TextInput",
                "name": "views",
                "label": "Views",
                "required": false,
                "type": "number",
                "inputMode": "numeric",
            })
        );
        let rating = schema(TextInput::new(Post::RATING));
        assert_eq!(
            (&rating["type"], &rating["inputMode"], &rating["nullable"]),
            (&json!("number"), &json!("decimal"), &json!(true))
        );
        assert_eq!(
            schema(TextInput::new(Post::RATING).integer())["inputMode"],
            json!("numeric")
        );
        assert_eq!(rules(TextInput::new(Post::VIEWS).numeric().integer()).len(), 1);
    }

    #[test]
    fn bounds_steps_and_defaults_are_written_in_the_columns_number_type() {
        let views = schema(
            TextInput::new(Post::VIEWS)
                .numeric()
                .min_value(0)
                .max_value(1_000)
                .step(10)
                .default(5),
        );
        assert_eq!(
            (
                &views["minValue"],
                &views["maxValue"],
                &views["step"],
                &views["default"]
            ),
            (&json!(0), &json!(1_000), &json!(10), &json!(5))
        );
        let rating = schema(
            TextInput::new(Post::RATING)
                .min_value(0.5)
                .max_value(f64::NAN)
                .step(0.5),
        );
        assert_eq!((&rating["minValue"], &rating["step"]), (&json!(0.5), &json!(0.5)));
        assert!(rating.get("maxValue").is_none());
        assert_eq!(
            schema(TextInput::new(Post::BODY).default("Hello"))["default"],
            json!("Hello")
        );
    }

    #[test]
    fn the_server_checks_the_type_and_the_bounds() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::VIEWS).min_value(1).max_value(10),
            TextInput::new(Post::RATING).max_value(5.0),
        ));
        for (value, valid) in [
            (json!(1), true),
            (json!("10"), true),
            (json!(0), false),
            (json!(11), false),
            (json!(2.5), false),
            (json!("many"), false),
        ] {
            assert_eq!(accepts(&form, "views", value.clone()), valid, "views {value}");
        }
        for (value, valid) in [
            (json!(4.5), true),
            (json!(null), true),
            (json!(5.5), false),
            (json!("NaN"), false),
        ] {
            assert_eq!(accepts(&form, "rating", value.clone()), valid, "rating {value}");
        }

        let whole = Form::<Post>::new().components((TextInput::new(Post::RATING).integer(),));
        assert!(accepts(&whole, "rating", json!(4)));
        assert!(!accepts(&whole, "rating", json!(4.5)));
    }

    #[test]
    fn an_unsigned_column_takes_a_whole_number_as_a_number_or_as_text() {
        let shares = TextInput::new(Post::SHARES).default(u64::MAX);
        assert_eq!(schema(shares)["default"], json!("18446744073709551615"));
        let form = Form::<Post>::new().components((TextInput::new(Post::SHARES),));
        for (value, valid) in [
            (json!(3), true),
            (json!(u64::MAX), true),
            (json!("18446744073709551615"), true),
            (json!("1.5"), false),
        ] {
            assert_eq!(accepts(&form, "shares", value.clone()), valid, "shares {value}");
        }
    }

    #[test]
    fn a_decimal_column_keeps_the_digits_as_typed() {
        let price = TextInput::new(Post::PRICE)
            .min_value(0.01)
            .default("19.99".parse::<Decimal>().unwrap());
        let price = schema(price);
        assert_eq!(price.get("type"), None);
        assert_eq!(
            (&price["inputMode"], &price["minValue"], &price["default"]),
            (&json!("decimal"), &json!(0.01), &json!("19.99"))
        );
        let form = Form::<Post>::new().components((TextInput::new(Post::PRICE).min_value(0.01),));
        for (value, valid) in [
            (json!("19.99"), true),
            (json!("0.0100000000000000000001"), true),
            (json!(19.99), true),
            (json!("0.001"), false),
            (json!("19,99"), false),
            (json!(null), false),
        ] {
            assert_eq!(accepts(&form, "price", value.clone()), valid, "price {value}");
        }
    }

    #[test]
    fn an_ip_address_column_requires_an_address() {
        let form = Form::<Post>::new().components((TextInput::new(Post::IP_ADDRESS),));
        for (value, valid) in [
            (json!("192.0.2.1"), true),
            (json!("2001:db8::1"), true),
            (json!(null), true),
            (json!("192.0.2.256"), false),
            (json!("localhost"), false),
        ] {
            assert_eq!(accepts(&form, "ip_address", value.clone()), valid, "ip_address {value}");
        }
    }
}
