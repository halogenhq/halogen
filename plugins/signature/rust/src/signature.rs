use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use halogen::custom::{BoxFuture, CustomEntry, CustomField, HostEntry, HostField};
use halogen::events::Origin;
use halogen::form::{Change, Check, FileRules, FormValue, Read, RelatedValue, Save, Upload};
use halogen::i18n::Label;
use halogen::table::{ImageColumn, Loaded, TernaryFilter};
use halogen::{HoldsValue, ModelColumn, NamedImage, PanelUser};
use laravel::auth::Ability;
use laravel::db::{self, IntoExpr, TransactionOutcome, col};
use laravel::lang;
use laravel::model::Model;
use laravel::time::Timestamp;
use laravel::validation::{Field, InvalidInput, Rule, RuleError, ValidationRule};
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};

use crate::props::{EntryProps, PadProps};
use crate::signed::{self, Held, NewSigned, Signed, SigningMethod};

const LONGEST_SIGNER: usize = 255;
const MAX_KILOBYTES: u32 = 512;

/// One signature of the records of `M`, which a field, an action's input, an entry, a column and a filter share.
///
/// Nobody changes a saved signature, and nobody clears it but those whom [`clearable_for`](Self::clearable_for) names.
pub struct Signature<M> {
    name: &'static str,
    label: Option<Label>,
    statement: Option<Label>,
    clearable_for: Option<Arc<dyn MayClear<M>>>,
}

impl<M> Clone for Signature<M> {
    fn clone(&self) -> Self {
        Self {
            name: self.name,
            label: self.label.clone(),
            statement: self.statement.clone(),
            clearable_for: self.clearable_for.clone(),
        }
    }
}

impl<M> fmt::Debug for Signature<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Signature")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl<M: Model> Signature<M> {
    /// The signature `name` of the records, which tells it from a record's others and names its field, its column and
    /// its filter.
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            label: None,
            statement: None,
            clearable_for: None,
        }
    }

    /// Sets what the field, the entry, the column and the filter are called, such as "Received by".
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets what the signer agrees to. Each signature keeps the words that its signer read.
    pub fn statement(mut self, statement: impl Into<Label>) -> Self {
        self.statement = Some(statement.into());
        self
    }

    /// Lets the users whom `ability` allows over the record clear a saved signature in the field, and sign again.
    /// Nobody may by default.
    pub fn clearable_for<U, F, Mk>(mut self, ability: F) -> Self
    where
        U: PanelUser,
        F: for<'r> Ability<U, &'r M, Mk> + 'static,
        Mk: 'static,
    {
        self.clearable_for = Some(Arc::new(ClearableFor {
            ability,
            types: PhantomData,
        }));
        self
    }

    /// The field that signs the record.
    #[track_caller]
    pub fn field(&self) -> HostField<M, Option<SignatureValue>> {
        let props = PadProps::new(self.statement.clone());
        self.dressed(<SignaturePad as CustomField>::related(self.name, props, self.clone()))
    }

    /// The input of an action's modal over `column`, whose `handle` gives the value to [`sign`](Self::sign). Name it
    /// as the signature.
    #[track_caller]
    pub fn input<I, C>(&self, column: C) -> HostField<I, C::Value>
    where
        C: ModelColumn<I>,
        C::Value: FormValue + HoldsValue<SignatureValue>,
    {
        let props = PadProps::new(self.statement.clone());
        self.dressed(<SignaturePad as CustomField>::new(column, props))
            .rule(Rule::custom(Accepted))
    }

    fn dressed<I, V>(&self, field: HostField<I, V>) -> HostField<I, V> {
        let field = field.uploads(
            FileRules::new()
                .image()
                .accepted_file_types(["image/png"])
                .max_size(MAX_KILOBYTES),
        );
        match &self.label {
            Some(label) => field.label(label.clone()),
            None => field,
        }
    }

    /// Who signed, when and on what, with the picture. It reads the form's [`field`](Self::field), so the form has it
    /// too.
    #[track_caller]
    pub fn entry(&self) -> HostEntry<M> {
        let entry = <SignatureEntry as CustomEntry>::related::<Self, M>(self.name, EntryProps::new());
        match &self.label {
            Some(label) => entry.label(label.clone()),
            None => entry,
        }
    }

    /// The picture, which the signer's name describes. Give it the field's `visible_for`.
    #[track_caller]
    pub fn column(&self) -> ImageColumn<M, Vec<String>, Loaded> {
        let column = ImageColumn::related(self.name, Images(self.clone()));
        match &self.label {
            Some(label) => column.label(label.clone()),
            None => column,
        }
    }

    /// Keeps the signed records, or those that nobody signed, in a panel whose users are `U`s. Whoever sees the table may
    /// use it, so leave it out of one that some users read without the field.
    pub fn filter<U: PanelUser>(&self) -> TernaryFilter<M> {
        let name = self.name;
        let filter = TernaryFilter::<M>::query(name)
            .true_label("Signed")
            .false_label("Not signed")
            .query_with(move |query: db::Builder<M>, _: &U, is_signed| {
                let signed = signed::rows::<M>().filter(col("name").eq(name)).select(["record_id"]);
                query.filter(if is_signed {
                    M::META.key.is_in(signed)
                } else {
                    M::META.key.is_not_in(signed)
                })
            });
        match &self.label {
            Some(label) => filter.label(label.clone()),
            None => filter,
        }
    }

    /// Signs `record` with `value`, the input of the running action's modal, for the request's user. The action's own
    /// `authorize` says who may.
    ///
    /// # Errors
    ///
    /// Names the input where nobody accepted the signature or where the record is signed already. It also fails when
    /// the disk or the database does.
    pub async fn sign(&self, record: &M, value: impl Into<Option<SignatureValue>>) -> laravel::Result<Signed> {
        let value = value.into().unwrap_or_default();
        if let Some(problem) = value.problem() {
            return Err(refused(self.name, problem));
        }
        if self.is_signed(record).await? {
            return Err(refused(self.name, lang::get!("The record is already signed.")));
        }
        let upload = Upload::take(value.upload.as_deref().unwrap_or_default()).await?;
        let signed = self.store(self.name, record, value, &upload).await?;
        if let Some(transaction) = db::observe_transaction() {
            let written = signed.clone();
            laravel::task::background(async move {
                if transaction.wait().await == TransactionOutcome::RolledBack {
                    written.delete_picture().await;
                }
                Ok(())
            })?;
        }
        Ok(signed)
    }

    /// The signature of `record`, or `None` where nobody signed.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find(&self, record: &M) -> laravel::Result<Option<Signed>> {
        self.rows_of(record).first().await
    }

    /// Whether somebody signed `record`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn is_signed(&self, record: &M) -> laravel::Result<bool> {
        self.rows_of(record).exists().await
    }

    /// Deletes the signature of `record` and its picture, whoever asks.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn clear(&self, record: &M) -> laravel::Result<()> {
        match self.find(record).await? {
            Some(held) => held.remove().await,
            None => Ok(()),
        }
    }

    fn rows_of(&self, record: &M) -> db::Builder {
        signed::rows::<M>()
            .filter(col("record_id").eq(signed::key_of(record)))
            .filter(col("name").eq(self.name))
    }

    // The signature of each of `records`, by the text of its key.
    async fn held(&self, records: &[&M]) -> laravel::Result<HashMap<String, Signed>> {
        let keys: Vec<_> = records
            .iter()
            .map(|record| signed::key_of(*record).into_expr())
            .collect();
        let held = signed::rows::<M>()
            .filter(col("record_id").is_in(keys))
            .filter(col("name").eq(self.name))
            .get::<Held<M::Key>>()
            .await?;
        Ok(held
            .into_iter()
            .map(|held| (held.record_id.to_string(), held.signed))
            .collect())
    }

    async fn clears(&self, record: Option<&M>) -> laravel::Result<bool> {
        match (&self.clearable_for, record) {
            (Some(rule), Some(record)) => rule.allows(record).await,
            _ => Ok(false),
        }
    }

    // Why the save can't leave `record`, which holds `held`, with `value`.
    async fn refusal(
        &self,
        record: Option<&M>,
        held: Option<&Signed>,
        value: Option<&SignatureValue>,
    ) -> laravel::Result<Option<String>> {
        match (held, value) {
            (None, None) => return Ok(None),
            (Some(held), Some(value)) if value.id == Some(held.id) => {
                let is_same = value.signer == held.signer && value.upload.is_none();
                return Ok((!is_same).then(|| lang::get!("The record is already signed.")));
            }
            _ => {}
        }
        if !is_panel() {
            return Ok(Some(lang::get!(
                "Only a form of the panel signs a record or clears its signature."
            )));
        }
        if held.is_some() && !self.clears(record).await? {
            return Ok(Some(match value {
                None => lang::get!("You may not clear this signature."),
                Some(_) => lang::get!("The record is already signed."),
            }));
        }
        Ok(match value {
            None => None,
            Some(value) if value.id.is_some() => Some(lang::get!("The signature isn't the one that the record holds.")),
            Some(value) => value.problem(),
        })
    }

    // Signs `record` with `value`, whose problems are ruled out, and names `field` where another request signed it
    // first.
    async fn store(&self, field: &str, record: &M, value: SignatureValue, upload: &Upload) -> laravel::Result<Signed> {
        let new = NewSigned {
            name: self.name,
            signer: value.signer.trim().to_owned(),
            method: value.method.unwrap_or(SigningMethod::Drawn),
            statement: self.statement.as_ref().map(Label::text),
        };
        match signed::store(record, new, upload).await {
            Err(error) if db::is_unique_violation(&error) => {
                Err(refused(field, lang::get!("The record is already signed.")))
            }
            stored => stored,
        }
    }
}

// Whether the request comes from the panel's own pages, where a user may act as another.
fn is_panel() -> bool {
    matches!(Origin::current(), Origin::Panel | Origin::Impersonation { .. })
}

fn refused(field: &str, problem: String) -> laravel::Error {
    InvalidInput::new().with(field, problem).into()
}

impl<M: Model> RelatedValue<M> for Signature<M> {
    type Value = Option<SignatureValue>;

    async fn load(&self, records: &[&M], _read: &Read) -> laravel::Result<Vec<Option<SignatureValue>>> {
        let held = self.held(records).await?;
        let mut values = Vec::with_capacity(records.len());
        for record in records {
            let key = signed::text_of(&signed::key_of(*record));
            let Some(signed) = held.get(&key) else {
                values.push(None);
                continue;
            };
            // A program reads who signed, and neither the picture nor what the user may do in the panel.
            let (url, clearable) = if is_panel() {
                (Some(signed.link().await?), Some(self.clears(Some(*record)).await?))
            } else {
                (None, None)
            };
            values.push(Some(SignatureValue {
                id: Some(signed.id),
                signer: signed.signer.clone(),
                method: Some(signed.method),
                upload: None,
                statement: signed.statement.clone(),
                signed_at: Some(signed.signed_at),
                url,
                clearable,
            }));
        }
        Ok(values)
    }

    async fn check(
        &self,
        record: Option<&M>,
        value: &Option<SignatureValue>,
        check: &Check<'_>,
    ) -> laravel::Result<()> {
        let held = match record {
            Some(record) => self.find(record).await?,
            None => None,
        };
        if let Some(problem) = self.refusal(record, held.as_ref(), value.as_ref()).await? {
            return Err(refused(check.field(), problem));
        }
        if let Some(upload) = value.as_ref().and_then(|value| value.upload.as_deref())
            && check.upload(upload).await?.is_none()
        {
            let problem = lang::get!("The signature's upload is gone. Sign again.");
            return Err(refused(check.field(), problem));
        }
        Ok(())
    }

    // Each read signs the link again, and who reads decides `clearable`.
    fn version(&self, value: &Option<SignatureValue>) -> Value {
        match value {
            Some(value) if value.id.is_some() => json!({ "id": value.id, "signer": value.signer }),
            value => json!(value),
        }
    }

    async fn save(
        &self,
        record: &M,
        value: Option<SignatureValue>,
        save: &Save<'_>,
    ) -> laravel::Result<Option<Change>> {
        // Another request may have signed or cleared since the check.
        let held: Option<Signed> = self.rows_of(record).lock_for_update().first().await?;
        if let Some(problem) = self.refusal(Some(record), held.as_ref(), value.as_ref()).await? {
            return Err(refused(save.field(), problem));
        }
        if value.as_ref().is_some_and(|value| value.id.is_some()) || (value.is_none() && held.is_none()) {
            return Ok(None);
        }
        if let Some(held) = &held {
            held.remove().await?;
        }
        let signed = match value {
            Some(value) => {
                let upload = save.upload(value.upload.as_deref().unwrap_or_default()).await?;
                let signed = self.store(save.field(), record, value, &upload).await?;
                save.on_rollback(signed.clone().delete_picture());
                Some(signed)
            }
            None => None,
        };
        Change::new(held.map(|held| held.signer), signed.map(|signed| signed.signer)).map(Some)
    }
}

// The signature as an image column loads it.
struct Images<M>(Signature<M>);

impl<M: Model> RelatedValue<M> for Images<M> {
    type Value = Vec<NamedImage>;

    async fn load(&self, records: &[&M], _read: &Read) -> laravel::Result<Vec<Vec<NamedImage>>> {
        let held = self.0.held(records).await?;
        let mut images = Vec::with_capacity(records.len());
        for record in records {
            let key = signed::text_of(&signed::key_of(*record));
            images.push(match held.get(&key) {
                Some(signed) => vec![NamedImage {
                    name: signed.signer.clone(),
                    url: Some(signed.link().await?),
                    ..NamedImage::default()
                }],
                None => Vec::new(),
            });
        }
        Ok(images)
    }

    async fn save(&self, _record: &M, _value: Vec<NamedImage>, _save: &Save<'_>) -> laravel::Result<Option<Change>> {
        Ok(None)
    }
}

/// A signature as a form holds it: the one that the record holds, with its `id`, or one that the form gives, with its
/// `upload`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SignatureValue {
    /// The saved signature's own key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// The name of the person who signed.
    #[serde(deserialize_with = "or_empty")]
    pub signer: String,
    /// How they signed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<SigningMethod>,
    /// The token of a new signature's picture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload: Option<String>,
    /// What the signer of a saved one agreed to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement: Option<String>,
    /// When the save stored it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<String>")]
    pub signed_at: Option<Timestamp>,
    /// The link of the picture, in the panel's own pages alone, which ends after thirty minutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Whether the user may clear it, in the panel's own pages alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearable: Option<bool>,
}

// Laravel reads an empty text as null.
fn or_empty<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    Option::deserialize(deserializer).map(Option::unwrap_or_default)
}

impl SignatureValue {
    // What is wrong with a new signature.
    fn problem(&self) -> Option<String> {
        let signer = self.signer.trim();
        if self.method.is_none() || self.upload.as_deref().is_none_or(str::is_empty) {
            return Some(lang::get!(
                "Accept the signature before you save, or clear the name and the box."
            ));
        }
        (signer.is_empty() || signer.chars().count() > LONGEST_SIGNER)
            .then(|| lang::get!("Type the signer's name, in at most 255 characters."))
    }
}

impl FormValue for SignatureValue {
    type Input = Self;

    fn decode(value: Value) -> Option<Self> {
        serde_json::from_value(value).ok()
    }

    fn encode(input: Self) -> Value {
        serde_json::to_value(input).unwrap_or(Value::Null)
    }

    fn json_schema() -> Schema {
        SchemaGenerator::default().into_root_schema_for::<Self>()
    }
}

// The rule of an action's input, so that its `handle` never starts with a signature that nobody accepted.
struct Accepted;

impl ValidationRule for Accepted {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        // The form itself refuses what isn't a signature.
        let value = field.value.and_then(|value| value.deserialize::<SignatureValue>().ok());
        match value.and_then(|value| value.problem()) {
            Some(problem) => Err(RuleError::invalid(problem)),
            None => Ok(()),
        }
    }
}

struct SignaturePad;

impl CustomField for SignaturePad {
    const COMPONENT: &'static str = crate::PAD;
    type Props = PadProps;
    type Value = SignatureValue;
}

struct SignatureEntry;

impl CustomEntry for SignatureEntry {
    const COMPONENT: &'static str = crate::ENTRY;
    type Props = EntryProps;
    type Value = SignatureValue;
}

// The ability of `clearable_for`, whose user's type the panel alone knows.
trait MayClear<M>: Send + Sync {
    fn allows<'r>(&'r self, record: &'r M) -> BoxFuture<'r, bool>;
}

struct ClearableFor<U, F, Mk> {
    ability: F,
    types: PhantomData<fn() -> (U, Mk)>,
}

impl<M, U, F, Mk> MayClear<M> for ClearableFor<U, F, Mk>
where
    M: Sync + 'static,
    U: PanelUser,
    F: for<'r> Ability<U, &'r M, Mk> + 'static,
    Mk: 'static,
{
    fn allows<'r>(&'r self, record: &'r M) -> BoxFuture<'r, bool> {
        let ability = self.ability;
        Box::pin(async move {
            match halogen::user::<U>().await {
                Ok(user) => Ok(ability.check(Some(&user), record).await?.allowed()),
                Err(_) => Ok(false),
            }
        })
    }
}
