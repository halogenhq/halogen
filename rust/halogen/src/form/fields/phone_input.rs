use std::marker::PhantomData;
use std::sync::Arc;

use laravel::validation::{self, Message, Rule, RuleError, ValidationRule};
use rlibphonenumber::{PHONE_NUMBER_UTIL, PhoneNumber, PhoneNumberFormat, Region};

use crate::form::word;
use crate::form::{Field, FormValue, RuleKind, SchemaError, field};
use crate::model_column::{ModelColumn, Text};
use crate::schema::{self, Autocomplete, PhoneFormat};

/// A phone number input: it stores the number in E.164, such as `+842438260199`, in a text column, shows it
/// grouped as people write it, and picks its country from a searchable list. It refuses a text that isn't a valid
/// number, by the numbering plans of libphonenumber, and one with an extension, which E.164 has no place for.
///
/// ```ignore
/// PhoneInput::new(Venue::phone).default_country("VN").only(["VN", "SG", "TH"])
/// ```
///
/// A [`TextColumn::phone`](crate::table::TextColumn::phone) and a
/// [`TextEntry::phone`](crate::entries::TextEntry::phone) show the number with a link that calls it.
pub struct PhoneInput<M> {
    spec: PhoneInputSpec,
    model: PhantomData<fn() -> M>,
}

struct PhoneInputSpec {
    field: Field,
    default_country: Option<String>,
    only: Option<Vec<String>>,
    format: Option<PhoneFormat>,
    autocomplete: Option<Autocomplete>,
}

impl<M> std::fmt::Debug for PhoneInput<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PhoneInput")
            .field("default_country", &self.spec.default_country)
            .field("only", &self.spec.only)
            .field("format", &self.spec.format)
            .finish_non_exhaustive()
    }
}

impl<M> PhoneInput<M> {
    /// A phone number input that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        let mut field = Field::of(&column, <C::Value as Text>::NULLABLE);
        field.set_json_schema(<String as FormValue>::json_schema);
        let mut spec = PhoneInputSpec {
            field,
            default_country: None,
            only: None,
            format: None,
            autocomplete: None,
        };
        spec.settle();
        Self {
            spec,
            model: PhantomData,
        }
    }

    /// Reads a number without a calling code as one of `country`, an ISO 3166-1 alpha-2 code such as `VN`, which the
    /// input also starts with. Without it, a number needs its calling code, as in `+84 24 3826 0199`, unless the user
    /// picks a country.
    pub fn default_country(mut self, country: impl Into<String>) -> Self {
        self.spec.default_country = Some(country.into());
        self.spec.settle();
        self
    }

    /// Takes the numbers of `countries` alone, as ISO 3166-1 alpha-2 codes, in the order that the picker offers them.
    pub fn only<C: Into<String>>(mut self, countries: impl IntoIterator<Item = C>) -> Self {
        self.spec.only = Some(countries.into_iter().map(Into::into).collect());
        self.spec.settle();
        self
    }

    /// Shows the number in `format`, [`PhoneFormat::International`] unless it says otherwise. The column holds E.164
    /// either way.
    pub fn format(mut self, format: PhoneFormat) -> Self {
        self.spec.format = (format != PhoneFormat::International).then_some(format);
        self
    }

    /// Sets what the browser may fill the input with, [`Autocomplete::Tel`] unless it says otherwise. Turn it off with
    /// [`Autocomplete::Off`] for a number that isn't the user's own.
    pub fn autocomplete(mut self, autocomplete: Autocomplete) -> Self {
        self.spec.autocomplete = (autocomplete != Autocomplete::Tel).then_some(autocomplete);
        self
    }

    /// Sets the number the create page starts with, in E.164, which a create also writes when the input leaves the
    /// field out.
    pub fn default(mut self, number: impl Into<String>) -> Self {
        self.spec.field.set_default(number.into().into());
        self
    }

    /// Sets the number the create page starts with for the user who opens it, which `default` gives. A create also
    /// writes it when the input leaves the field out, as with [`default`](Self::default).
    pub fn default_with<U, S>(mut self, default: impl Fn(&U) -> S + Send + Sync + 'static) -> Self
    where
        U: Send + Sync + 'static,
        S: Into<String>,
    {
        self.spec
            .field
            .set_default_with(default, |number| Some(number.into().into()));
        self
    }
}

impl PhoneInputSpec {
    // After each setter, so that the field reads and checks numbers by the countries of all of them.
    fn settle(&mut self) {
        let numbers = Arc::new(Numbers {
            default_country: self.default_country.as_deref().and_then(region),
            only: self
                .only
                .as_ref()
                .map(|only| only.iter().filter_map(|country| region(country)).collect()),
        });
        let rule = Rule::custom(ValidNumber(Arc::clone(&numbers)));
        self.field.rules_mut().replace(RuleKind::Phone, rule);
        self.field.set_normalize(move |text| numbers.normalize(text));
        self.field
            .set_value_description("A phone number in E.164, such as +842438260199.");
        let problem = self.country_problem();
        self.field.set_option_problem(problem);
    }

    fn country_problem(&self) -> Option<SchemaError> {
        let field = [self.field.name()];
        let only = self.only.as_deref().unwrap_or_default();
        let unknown = only
            .iter()
            .chain(&self.default_country)
            .find(|country| region(country).is_none());
        if let Some(code) = unknown {
            return Some(SchemaError::UnknownCode {
                field,
                code: code.clone(),
                standard: "the ISO 3166-1 alpha-2 code of a country with phone numbers",
            });
        }
        if self.only.as_ref().is_some_and(Vec::is_empty) {
            return Some(SchemaError::NoCountries { field });
        }
        let mut named = only.iter().enumerate();
        if let Some((_, code)) = named.find(|(index, code)| only[..*index].contains(code)) {
            return Some(SchemaError::RepeatedCode {
                field,
                code: code.clone(),
                setter: "only",
            });
        }
        let default = self.default_country.as_ref()?;
        (!only.is_empty() && !only.contains(default)).then(|| SchemaError::UnofferedCountry {
            field,
            country: default.clone(),
        })
    }

    fn to_builtin(&self) -> schema::PhoneInput {
        schema::PhoneInput {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            default_country: self.default_country.clone(),
            countries: self.only.clone().unwrap_or_default(),
            format: self.format,
            autocomplete: self.autocomplete,
        }
    }
}

field!(PhoneInput, PhoneInputSpec);

// `001` is the region of the numbers that no country has, such as `+800`. The library's own parser takes a code in any
// case, where the browser and the other languages take it in capitals alone.
fn region(country: &str) -> Option<Region> {
    PHONE_NUMBER_UTIL
        .get_supported_regions()
        .find(|region| *region != Region::World && region.as_region_str().as_str() == country)
}

#[derive(Debug)]
struct Numbers {
    default_country: Option<Region>,
    only: Option<Vec<Region>>,
}

impl Numbers {
    fn read(&self, text: &str) -> Result<PhoneNumber, &'static str> {
        let number = PHONE_NUMBER_UTIL
            .parse(text, self.default_country)
            .ok()
            .filter(PhoneNumber::is_valid)
            .ok_or("validation.phone")?;
        if number
            .extension
            .as_deref()
            .is_some_and(|extension| !extension.is_empty())
        {
            return Err("validation.phone_extension");
        }
        match &self.only {
            Some(only) if !number.get_region_code().is_some_and(|region| only.contains(&region)) => {
                Err("validation.phone_country")
            }
            _ => Ok(number),
        }
    }

    // A text that isn't a number stays as it is, for the rule to refuse.
    fn normalize(&self, text: &str) -> String {
        self.read(text).map_or_else(
            |_| text.trim().to_owned(),
            |number| number.format_as(PhoneNumberFormat::E164).into_owned(),
        )
    }
}

#[derive(Debug, Clone)]
struct ValidNumber(Arc<Numbers>);

impl ValidationRule for ValidNumber {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value.filter(|value| !value.is_null()) else {
            return Ok(());
        };
        let read = value
            .as_str()
            .ok_or("validation.phone")
            .and_then(|text| self.0.read(text));
        match read {
            Ok(_) => Ok(()),
            Err(key) => Err(field.reject(Message::new(word(key).await))),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::ValidationError;
    use serde::Deserialize;
    use serde_json::{Map, Value, json};

    use super::*;
    use crate::form::{Form, FormComponentSpec, Operation};
    use crate::model_column::fixtures::Post;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Case {
        name: String,
        text: String,
        default_country: Option<String>,
        only: Option<Vec<String>>,
        value: String,
        error: Option<String>,
    }

    fn cases() -> Vec<Case> {
        let vector: Value =
            serde_json::from_str(include_str!("../../../../../conformance/vectors/phone-numbers.json")).unwrap();
        serde_json::from_value(vector["cases"].clone()).unwrap()
    }

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn errors(form: &Form<Post>, value: Value) -> Vec<String> {
        let input = Map::from_iter([("body".to_owned(), value)]);
        let no_unique = |_| -> Rule { unreachable!("no field is unique") };
        match ready(form.spec.rules(Operation::Edit, no_unique).validate(&input)) {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn each_case_of_the_vector_is_written_or_refused() {
        for case in cases() {
            let mut input = PhoneInput::new(Post::BODY);
            if let Some(country) = case.default_country {
                input = input.default_country(country);
            }
            if let Some(countries) = case.only {
                input = input.only(countries);
            }
            let value = input.spec.field.dehydrate_state(json!(case.text));
            assert_eq!(value, json!(case.value), "{}", case.name);
            let form = Form::<Post>::new().components((input,));
            let wanted: Vec<String> = case
                .error
                .iter()
                .map(|key| {
                    crate::form::Wording::english()
                        .message(key)
                        .replace(":attribute", "body")
                })
                .collect();
            assert_eq!(errors(&form, value), wanted, "{}", case.name);
        }
    }

    #[test]
    fn an_empty_number_is_null_in_a_column_that_takes_it() {
        let nullable = PhoneInput::new(Post::BODY);
        assert_eq!(nullable.spec.field.dehydrate_state(json!("  ")), Value::Null);
        let required = PhoneInput::new(Post::TITLE);
        assert_eq!(required.spec.field.dehydrate_state(json!("  ")), json!(""));
    }

    #[test]
    fn a_phone_input_sends_what_differs_from_its_defaults() {
        let any = PhoneInput::new(Post::TITLE)
            .format(PhoneFormat::International)
            .autocomplete(Autocomplete::Tel);
        assert_eq!(
            serde_json::to_value(any.spec.to_schema()).unwrap(),
            json!({ "component": "PhoneInput", "name": "title", "label": "Title", "required": false })
        );
        let local = PhoneInput::new(Post::BODY)
            .default_country("VN")
            .only(["VN", "SG"])
            .format(PhoneFormat::National)
            .autocomplete(Autocomplete::Off);
        assert_eq!(
            serde_json::to_value(local.spec.to_schema()).unwrap(),
            json!({
                "component": "PhoneInput",
                "name": "body",
                "label": "Body",
                "required": false,
                "nullable": true,
                "defaultCountry": "VN",
                "countries": ["VN", "SG"],
                "format": "national",
                "autocomplete": "off",
            })
        );
    }

    #[test]
    fn the_boot_refuses_countries_that_the_input_cannot_read() {
        let problem = |input: PhoneInput<Post>| {
            Form::<Post>::new()
                .components((input,))
                .spec
                .check(&[])
                .unwrap_err()
                .to_string()
        };
        let input = || PhoneInput::new(Post::BODY);
        for (input, wanted) in [
            (input().only(["VN", "vn"]), "offers `vn`"),
            (input().default_country("001"), "offers `001`"),
            (input().only(Vec::<String>::new()), "takes no country"),
            (input().only(["VN", "SG", "VN"]), "names `VN` twice in `only`"),
            (input().default_country("US").only(["VN"]), "`US`"),
            (input().only(["VN"]).default_country("US"), "`US`"),
        ] {
            let problem = problem(input);
            assert!(problem.contains(wanted), "{problem}");
        }
    }

    #[test]
    fn a_program_reads_what_the_number_is() {
        let schema = PhoneInput::new(Post::BODY)
            .helper_text("The box office.")
            .spec
            .field
            .json_schema();
        assert_eq!(
            schema.get("description"),
            Some(&json!(
                "The box office. A phone number in E.164, such as +842438260199."
            ))
        );
    }
}
