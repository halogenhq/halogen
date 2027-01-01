use std::pin::Pin;
use std::sync::{PoisonError, RwLock};

use halogen::PanelUser;
use halogen::events::Origin;
use laravel::db::{self, Decode, FromRow, Row, Value, col};
use laravel::event::{Dispatcher, Event};
use laravel::model::{Deleted, Model};
use laravel::storage;
use laravel::time::{Timestamp, ToSpan};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// The application's own migration makes it.
const TABLE: &str = "halogen_signatures";

// As long as a private `FileUpload`'s link works.
const LINK_MINUTES: i64 = 30;

/// How somebody signed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SigningMethod {
    /// They drew in the box.
    Drawn,
    /// They took their typed name for their signature.
    Typed,
}

/// A signature that a record holds, a row of `halogen_signatures`.
#[derive(Clone, Debug, PartialEq, Eq, FromRow)]
pub struct Signed {
    pub id: i64,
    /// The signature's name among the record's own, such as `receipt`.
    pub name: String,
    /// The name of the person who signed.
    pub signer: String,
    pub method: SigningMethod,
    /// What the signer agreed to, in the words that they read.
    pub statement: Option<String>,
    /// The ID of the user who was signed in on the device, or of the one who acted as them.
    pub collected_by: Option<String>,
    pub signed_at: Timestamp,
    disk: String,
    path: String,
}

impl Signed {
    /// The bytes of the picture, a PNG of dark ink on white, such as for a PDF or an email.
    ///
    /// # Errors
    ///
    /// When the disk can't read the picture.
    pub async fn picture(&self) -> laravel::Result<Vec<u8>> {
        Ok(storage::disk(&self.disk)?.get(&self.path).await?.to_vec())
    }

    pub(crate) async fn link(&self) -> laravel::Result<String> {
        storage::disk(&self.disk)?
            .temporary_url(&self.path, LINK_MINUTES.minutes())
            .await
    }

    // Deletes the signature, and its picture once the transaction commits.
    pub(crate) async fn remove(&self) -> laravel::Result<()> {
        db::table(TABLE).filter(col("id").eq(self.id)).delete().await?;
        let (disk, path) = (self.disk.clone(), self.path.clone());
        db::after_commit(move || async move {
            delete_picture(&disk, &path).await;
            Ok(())
        })
        .await
    }

    // Deletes the picture that a write which rolled back leaves.
    pub(crate) async fn delete_picture(self) {
        delete_picture(&self.disk, &self.path).await;
    }
}

async fn delete_picture(disk: &str, path: &str) {
    let deleted = async { storage::disk(disk)?.delete(path).await };
    if let Err(error) = deleted.await {
        laravel::report(error);
    }
}

// A signature with the key of the record that holds it.
pub(crate) struct Held<K> {
    pub(crate) record_id: K,
    pub(crate) signed: Signed,
}

impl<K: Decode> FromRow for Held<K> {
    fn from_row(row: &Row) -> laravel::Result<Self> {
        Ok(Self {
            record_id: row.try_get("record_id")?,
            signed: Signed::from_row(row)?,
        })
    }
}

// The rows of the signatures of `M`'s records.
pub(crate) fn rows<M: Model>() -> db::Builder {
    db::table(TABLE).filter(col("record_type").eq(M::META.morph))
}

// The value of `record`'s key, which `record_id` holds in the key's own type.
pub(crate) fn key_of<M: Model>(record: &M) -> Value<'_> {
    let key = M::META.key.name();
    M::META
        .columns
        .iter()
        .find(|column| column.name == key)
        .map_or(Value::Text(None), |column| (column.value)(record))
}

// A key's text, as `Display` writes the key that a row holds.
pub(crate) fn text_of(key: &Value<'_>) -> String {
    match key {
        Value::SmallInteger(Some(key)) => key.to_string(),
        Value::Integer(Some(key)) => key.to_string(),
        Value::BigInteger(Some(key)) => key.to_string(),
        Value::UnsignedInteger(Some(key)) => key.to_string(),
        Value::Uuid(Some(key)) => key.to_string(),
        Value::Ulid(Some(key)) => key.to_string(),
        Value::Text(Some(key)) => key.to_string(),
        _ => String::new(),
    }
}

// Deletes a deleted record's signatures in the delete's own transaction.
pub(crate) fn listen<M: Model>(events: &mut Dispatcher) {
    events.listen_at_dispatch(|event: Event<Deleted<M>>| async move {
        let held = rows::<M>()
            .filter(col("record_id").eq(key_of(&event.model)))
            .get::<Signed>()
            .await?;
        for signed in held {
            signed.remove().await?;
        }
        Ok(())
    });
}

type Collector = fn() -> Pin<Box<dyn Future<Output = Option<String>> + Send>>;

/// Where the pictures of new signatures go, and who collects them. Each signature's row says where its own is.
pub(crate) struct Pictures {
    disk: Option<String>,
    directory: String,
    // One for each panel, whose users have a type of their own.
    collectors: RwLock<Vec<Collector>>,
}

impl Pictures {
    pub(crate) fn new(disk: Option<String>, directory: String) -> Self {
        Self {
            disk,
            directory,
            collectors: RwLock::default(),
        }
    }

    pub(crate) fn collected_by(&self, collector: Collector) {
        self.collectors
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .push(collector);
    }

    async fn collector(&self) -> Option<String> {
        if let Origin::Impersonation { impersonator } = Origin::current() {
            return Some(text_of_id(impersonator));
        }
        let collectors = self.collectors.read().unwrap_or_else(PoisonError::into_inner).clone();
        for collector in collectors {
            if let Some(user) = collector().await {
                return Some(user);
            }
        }
        None
    }
}

// The ID of the request's user, in a panel whose users are `U`s.
pub(crate) fn signed_in<U: PanelUser>() -> Pin<Box<dyn Future<Output = Option<String>> + Send>> {
    Box::pin(async {
        let user = halogen::user::<U>().await.ok()?;
        serde_json::to_value(user.auth_id()).ok().map(text_of_id)
    })
}

fn text_of_id(id: serde_json::Value) -> String {
    match id {
        serde_json::Value::String(id) => id,
        id => id.to_string(),
    }
}

/// What [`store`] writes of a new signature.
pub(crate) struct NewSigned {
    pub(crate) name: &'static str,
    pub(crate) signer: String,
    pub(crate) method: SigningMethod,
    pub(crate) statement: Option<String>,
}

// Keeps `upload` as the picture of `record`'s signature, and then its row. A row that the table refuses leaves no
// picture.
pub(crate) async fn store<M: Model>(
    record: &M,
    new: NewSigned,
    upload: &halogen::form::Upload,
) -> laravel::Result<Signed> {
    let pictures = laravel::resolve::<Pictures>().await?;
    let disk = match &pictures.disk {
        Some(disk) => disk.clone(),
        None => laravel::config().filesystems.default.clone(),
    };
    let name = laravel::str::random(40);
    let path = match pictures.directory.as_str() {
        "" => format!("{name}.png"),
        directory => format!("{directory}/{name}.png"),
    };
    let mut signed = Signed {
        id: 0,
        name: new.name.to_owned(),
        signer: new.signer,
        method: new.method,
        statement: new.statement,
        collected_by: pictures.collector().await,
        signed_at: laravel::now().timestamp(),
        disk,
        path,
    };
    storage::disk(&signed.disk)?
        .write_stream(&signed.path, upload.read().await?.stream)
        .await?;
    let row = db::values! {
        record_type: M::META.morph,
        record_id: key_of(record),
        name: &signed.name,
        signer: &signed.signer,
        method: signed.method,
        statement: signed.statement.clone(),
        collected_by: signed.collected_by.clone(),
        signed_at: signed.signed_at,
        disk: &signed.disk,
        path: &signed.path,
    };
    // In a transaction of its own, which an engine takes back alone.
    match db::transaction(async |_| db::table(TABLE).insert_get_id(row, "id").await).await {
        Ok(id) => {
            signed.id = id;
            Ok(signed)
        }
        Err(error) => {
            signed.delete_picture().await;
            Err(error)
        }
    }
}
