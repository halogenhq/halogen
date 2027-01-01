//! Signs the records of a Halogen panel: a field and an action's input in which somebody draws or types a signature on
//! a colleague's device, an entry, a column and a filter. It records that somebody signed, and doesn't prove who.
//!
//! [`Signature`] names one signature of a model's records, which the resource uses wherever it shows it:
//!
//! ```ignore
//! use halogen::ability;
//! use halogen_signature::{Signature, Signatures};
//!
//! fn receipt() -> Signature<Delivery> {
//!     Signature::new("receipt")
//!         .label("Received by")
//!         .statement("I received the parcels in good order.")
//!         .clearable_for(ability!(DeliveryPolicy::clear_signature))
//! }
//!
//! form.components((TextInput::new(Delivery::title), receipt().field()));
//! infolist.components((receipt().entry(),));
//! table.columns((receipt().column(),)).filters((receipt().filter::<User>(),));
//! ```
//!
//! The panel adds the plugin:
//!
//! ```ignore
//! Panel::new(AdminPolicy::view_panel).plugin_with(Signatures::new().disk("local").owner::<Delivery>())
//! ```
//!
//! The application makes the table `halogen_signatures`, whose migration the README has. The plugin speaks English and
//! Vietnamese, and the application's language files reword it or add a language.

mod props;
mod signature;
mod signed;

use halogen::{AnyPanel, AssetModule, CustomElements, Panel, PanelId, PanelUser, Plugin};
use laravel::auth::Authenticatable;
use laravel::config::filesystems::{DiskConfig, Filesystems};
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::event::Dispatcher;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::hash::PasswordHash;
use laravel::model::Model;
use serde::{Deserialize, Serialize};

pub use self::signature::{Signature, SignatureValue};
use self::signed::{Pictures, listen, signed_in};
pub use self::signed::{Signed, SigningMethod};

const BUNDLE: Embedded = laravel::embed!("dist");

const PAD: &str = "SignaturePad";
const ENTRY: &str = "SignatureEntry";

type Listen = fn(&mut Dispatcher);

/// What [`Signature`] needs of a panel: its elements, the disk of the pictures and the models that are signed. Where
/// several panels add the plugin, the first one's settings count, so give each the same.
#[derive(Clone, Debug)]
pub struct Signatures {
    disk: Option<String>,
    directory: String,
    owners: Vec<Listen>,
}

impl Default for Signatures {
    fn default() -> Self {
        Self::new()
    }
}

impl Signatures {
    /// The plugin, which keeps the pictures in the directory `signatures` of the application's default disk.
    pub fn new() -> Self {
        Self {
            disk: None,
            directory: "signatures".into(),
            owners: Vec::new(),
        }
    }

    /// Keeps the pictures on the disk `name`, a private one that signs URLs. The application doesn't start with
    /// another.
    pub fn disk(mut self, name: impl Into<String>) -> Self {
        self.disk = Some(name.into());
        self
    }

    /// Keeps the pictures in the directory `path` of the disk.
    pub fn directory(mut self, path: impl AsRef<str>) -> Self {
        self.directory = path.as_ref().trim_matches('/').to_owned();
        self
    }

    /// Deletes the signatures of a deleted `M` with it, in the delete's transaction, and their pictures once it
    /// commits. Name each model that is signed. A record in the trash keeps its signatures, and a delete of a query
    /// bypasses this, as it does every model event.
    pub fn owner<M: Model>(mut self) -> Self {
        self.owners.push(listen::<M>);
        self
    }

    fn disk_name<'a>(&'a self, disks: &'a Filesystems) -> &'a str {
        self.disk.as_deref().unwrap_or(&disks.default)
    }
}

impl<U: PanelUser, P: PanelId> Plugin<U, P> for Signatures {
    const ID: &'static str = "signature";
    // The schema version that the bundle in `dist` was built for, which its asset module lists too.
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    const MANIFEST_DIR: Option<&'static str> = Some(env!("CARGO_MANIFEST_DIR"));
    // Whose default disk holds the pictures without `disk`.
    type Config = Filesystems;

    fn providers(&self, providers: &mut Providers) {
        providers.add(SignatureServiceProvider(self.clone()));
    }

    fn register(&self, panel: Panel<U, P>, disks: &Filesystems) -> Panel<U, P> {
        panel
            .asset_module(
                AssetModule::embedded(CustomElements, "signature-panel", BUNDLE, "signature.js")
                    .components([PAD, ENTRY])
                    .stylesheets(["signature.css"])
                    .schema(1),
            )
            .content_security_policy_disk(self.disk_name(disks))
    }

    async fn boot(&self, _panel: &AnyPanel<U>, disks: &Filesystems) -> laravel::Result<()> {
        if let Some(problem) = disk_problem(disks, self.disk_name(disks), 0) {
            return Err(laravel::Error::msg(format!(
                "the signatures are kept on a private disk that signs URLs, and {problem}: name another with \
                 `Signatures::disk`"
            )));
        }
        laravel::resolve::<Pictures>().await?.collected_by(signed_in::<U>);
        Ok(())
    }
}

// What keeps the disk `name` from holding pictures that only the panel's pages show. An S3 bucket's policy, out of the
// plugin's sight, decides who reads its files, whether it has a public URL or not.
fn disk_problem(disks: &Filesystems, name: &str, depth: usize) -> Option<String> {
    let open = || Some(format!("anybody reads the files of the disk `{name}`"));
    match disks.disks.get(name) {
        None => Some(format!("the application has no disk named `{name}`")),
        Some(DiskConfig::Local(disk)) if disk.public => open(),
        Some(DiskConfig::Local(disk)) if disk.mount.is_none() => {
            Some(format!("the disk `{name}` signs no URLs without a mount"))
        }
        Some(DiskConfig::LaravelCloud(disk)) if disk.public_url.is_some() => open(),
        Some(DiskConfig::ReadThrough(_)) if depth > disks.disks.len() => {
            Some(format!("the disk `{name}` reads through itself"))
        }
        Some(DiskConfig::ReadThrough(disk)) => {
            disk_problem(disks, &disk.primary, depth + 1).or_else(|| disk_problem(disks, &disk.fallback, depth + 1))
        }
        Some(_) => None,
    }
}

// Once for the application, with the first panel's plugin.
struct SignatureServiceProvider(Signatures);

impl ServiceProvider for SignatureServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.translations(laravel::embed!("lang"));
        app.instance(Pictures::new(self.0.disk.clone(), self.0.directory.clone()));
        for listen in &self.0.owners {
            listen(app.events());
        }
    }
}

/// The user whom the plugin directory's check signs in.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CheckUser {
    pub id: i64,
}

impl Authenticatable for CheckUser {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

#[cfg(test)]
mod tests {
    use laravel::config::filesystems::{LaravelCloudDisk, LocalDisk, ReadThroughDisk, S3Disk};

    use super::*;

    #[test]
    fn only_a_private_disk_that_signs_urls_holds_the_pictures() {
        let mut disks = Filesystems::default();
        disks
            .add_disk("unmounted", LocalDisk::new("unmounted"))
            .add_disk(
                "bucket",
                S3Disk::new("signatures", "us-east-1").public_url("https://cdn.example.com"),
            )
            .add_disk(
                "website",
                LaravelCloudDisk::new("website", "https://account.r2.example.com", "key", "secret")
                    .public_url("https://website.example.com"),
            )
            .add_disk("through", ReadThroughDisk::new("bucket", "public"))
            .add_disk("loop", ReadThroughDisk::new("bucket", "loop"));
        let problem = |name| disk_problem(&disks, name, 0);

        assert_eq!(problem("local"), None);
        assert_eq!(problem("bucket"), None, "a URL doesn't make a bucket public");
        assert_eq!(
            problem("public").as_deref(),
            Some("anybody reads the files of the disk `public`")
        );
        assert_eq!(
            problem("website").as_deref(),
            Some("anybody reads the files of the disk `website`")
        );
        assert_eq!(
            problem("through").as_deref(),
            Some("anybody reads the files of the disk `public`")
        );
        assert_eq!(problem("loop").as_deref(), Some("the disk `loop` reads through itself"));
        assert_eq!(
            problem("unmounted").as_deref(),
            Some("the disk `unmounted` signs no URLs without a mount")
        );
        assert_eq!(
            problem("attic").as_deref(),
            Some("the application has no disk named `attic`")
        );
    }
}
