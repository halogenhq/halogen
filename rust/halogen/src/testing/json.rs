use laravel::testing::TestResponse;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::contract::{Wire, assert_contract};
use crate::IntoModelColumns;
use crate::schema::{ActionModal, OptionForm, SelectOption, SelectTable};

/// Reads the JSON that a panel's endpoints answer outside its pages, each checked against its
/// definition in Halogen's contract with the `contract-checks` feature, as a page's props are: a
/// relationship select's options, option form and table, what an action's modal shows, an upload's
/// token, and the errors of a request that sends JSON, such as a column's update.
///
/// ```ignore
/// let form = app.halogen()
///     .option_form::<PostResource>(FieldPath::relationship(Post::tags))
///     .acting_as(&editor)
///     .await
///     .assert_option_form();
/// assert_eq!(form.heading, "Create tag");
///
/// let token = app.halogen()
///     .upload::<PostResource>(Post::cover, Attachment::fake_image("cover.png", 640, 360))
///     .acting_as(&editor)
///     .await
///     .assert_upload_token();
/// ```
pub trait AssertsHalogenJson {
    /// Reads the options that a relationship select's or a page's option search answers, as
    /// [`TestPanel::options`](super::TestPanel::options) asks for them.
    ///
    /// # Panics
    ///
    /// When the request failed, or its answer isn't the contract's list of `SelectOption`.
    fn assert_options(&self) -> Vec<SelectOption>;

    /// Reads a page of the options that a relationship select's option search answers for
    /// `?page=`, with their total.
    ///
    /// # Panics
    ///
    /// When the request failed, or its answer isn't the contract's `SelectOptionPaginator`.
    fn assert_option_page(&self) -> OptionPage;

    /// Reads the option form that a relationship select's modal shows, as
    /// [`TestPanel::option_form`](super::TestPanel::option_form) and
    /// [`edit_option_form`](super::TestPanel::edit_option_form) ask for it.
    ///
    /// # Panics
    ///
    /// When the request failed, or its answer isn't the contract's `OptionForm`.
    fn assert_option_form(&self) -> OptionForm;

    /// Reads the table that a relationship select opens to choose from, as
    /// [`TestPanel::select_table`](super::TestPanel::select_table) and
    /// [`TestRelationManager::linkable_table`](super::TestRelationManager::linkable_table) ask for it.
    ///
    /// # Panics
    ///
    /// When the request failed, or its answer isn't the contract's `SelectTable`.
    fn assert_select_table(&self) -> SelectTable;

    /// Reads what an action's modal shows of its record, as
    /// [`TestPanel::action_modal`](super::TestPanel::action_modal) and
    /// [`footer_action_modal`](super::TestPanel::footer_action_modal) ask for it.
    ///
    /// # Panics
    ///
    /// When the request failed, or its answer isn't the contract's `ActionModal`.
    fn assert_action_modal(&self) -> ActionModal;

    /// Reads the token of an upload, which a save submits in the file's place, as
    /// [`TestPanel::upload`](super::TestPanel::upload) asks for it.
    ///
    /// # Panics
    ///
    /// When the upload failed, or its answer isn't the contract's `UploadToken`.
    fn assert_upload_token(&self) -> String;

    /// Asserts that a request that sends JSON, such as a column's update with `accept:
    /// application/json`, failed validation with a `422` whose errors, the contract's
    /// `ValidationErrorResponse`, name the fields of each of `columns`, as `[Comment::status]`, or a
    /// tuple to mix their types.
    ///
    /// # Panics
    ///
    /// When the answer isn't a `422`, isn't the contract's `ValidationErrorResponse`, or has no error
    /// for one of `columns`.
    fn assert_halogen_invalid<M>(&self, columns: impl IntoModelColumns<M>) -> &Self;

    /// Asserts that an upload failed the rules of its field, as
    /// [`assert_halogen_invalid`](Self::assert_halogen_invalid) does: a `422` with an error on the
    /// uploaded `file`.
    ///
    /// # Panics
    ///
    /// As `assert_halogen_invalid` does.
    fn assert_upload_invalid(&self) -> &Self;
}

impl AssertsHalogenJson for TestResponse {
    #[track_caller]
    fn assert_options(&self) -> Vec<SelectOption> {
        read(self, Wire::Options, "the options")
    }

    #[track_caller]
    fn assert_option_page(&self) -> OptionPage {
        read(self, Wire::OptionPage, "the page of options")
    }

    #[track_caller]
    fn assert_option_form(&self) -> OptionForm {
        read(self, Wire::OptionForm, "the option form")
    }

    #[track_caller]
    fn assert_select_table(&self) -> SelectTable {
        read(self, Wire::SelectTable, "the select's table")
    }

    #[track_caller]
    fn assert_action_modal(&self) -> ActionModal {
        read(self, Wire::ActionModal, "what the action's modal shows")
    }

    #[track_caller]
    fn assert_upload_token(&self) -> String {
        #[derive(serde::Deserialize)]
        struct UploadToken {
            token: String,
        }
        read::<UploadToken>(self, Wire::UploadToken, "the upload's token").token
    }

    #[track_caller]
    fn assert_halogen_invalid<M>(&self, columns: impl IntoModelColumns<M>) -> &Self {
        assert_invalid(self, &columns.into_names())
    }

    #[track_caller]
    fn assert_upload_invalid(&self) -> &Self {
        assert_invalid(self, &["file"])
    }
}

#[track_caller]
fn assert_invalid<'a>(response: &'a TestResponse, fields: &[&str]) -> &'a TestResponse {
    let status = response.status();
    assert_eq!(
        status.as_u16(),
        422,
        "expected the request to fail validation, but it answered {status}: {}",
        response.text()
    );
    let json = response.json();
    assert_contract(Wire::ValidationErrorResponse, "the validation errors", &json);
    let errors = json["errors"].as_object().cloned().unwrap_or_default();
    for field in fields {
        assert!(
            errors.contains_key(*field),
            "expected an error for `{field}`, but the errors are {}",
            Value::Object(errors.clone())
        );
    }
    response
}

/// A page of a relationship select's options, as
/// [`assert_option_page`](AssertsHalogenJson::assert_option_page) reads it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OptionPage {
    /// The page's options.
    #[serde(rename = "data")]
    pub options: Vec<SelectOption>,
    /// The page's number, from 1.
    pub current_page: u64,
    /// The number of the last page.
    pub last_page: u64,
    /// How many options a page holds.
    pub per_page: u64,
    /// How many records the search finds across the pages.
    pub total: u64,
}

#[track_caller]
fn read<T: DeserializeOwned>(response: &TestResponse, wire: Wire, what: &str) -> T {
    let status = response.status();
    assert!(
        status.is_success(),
        "expected {what}, but the request failed with {status}: {}",
        response.text()
    );
    let json = response.json();
    assert_contract(wire, what, &json);
    serde_json::from_value(json).unwrap_or_else(|error| panic!("expected {what}, which don't parse: {error}"))
}
