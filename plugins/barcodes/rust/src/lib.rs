//! Shows, scans and prints barcodes and QR codes in a Halogen panel.
//!
//! Name the code in the form, the table and the record's page:
//!
//! ```ignore
//! use halogen_barcodes::{Barcode, BarcodeFormat};
//!
//! form.components((
//!     TextInput::new(Product::name),
//!     Barcode::new(Product::barcode).format(BarcodeFormat::Ean13).input().unique(),
//! ));
//! table.columns((TextColumn::new(Product::name), barcode().column("code")));
//! infolist.components((barcode().entry("code"),));
//! ```
//!
//! The panel adds the plugin, which opens a record by its scanned code too:
//!
//! ```ignore
//! Panel::new(any_user::<User>)
//!     .resource::<ProductResource>()
//!     .plugin_with(Barcodes::default().opens::<ProductResource>(Product::barcode))
//! ```

mod barcode;
mod camera;
mod format;
mod labels;
mod scan;
mod size;

use std::any::Any;
use std::sync::{Arc, OnceLock};

use halogen::csp::Directive;
use halogen::custom::{BoxFuture, CustomPage, PageHandler};
use halogen::{
    AnyPanel, AssetModule, CustomElements, HoldsValue, HookRegistration, IntoAbility, ModelColumn, ModelResource,
    Panel, PanelId, PanelUser, Plugin, RenderHook,
};
use laravel::auth::{Ability, Access};
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::model::Model;

pub use self::barcode::Barcode;
pub use self::format::{BarcodeFormat, ValidBarcode};
use self::labels::LabelsPage;
pub use self::labels::{BarcodeLabels, Labels, PrintLabels};
use self::scan::{FindByCode, Lookup, ScanButton, ScanProps};
pub use self::size::LabelSize;

const BUNDLE: Embedded = laravel::embed!("dist");

const INPUT: &str = "BarcodesInput";
const IMAGE: &str = "BarcodesImage";
const SCAN: &str = "BarcodesScan";
const LABELS: &str = "BarcodesLabels";

/// The elements of [`Barcode`], the page of its labels, and a button in the top bar that opens the record of a scanned
/// code.
#[derive(Clone, Default)]
pub struct Barcodes {
    lookups: Vec<Lookup>,
    has_camera: bool,
    // A `Visibility` of the panel's user.
    visibility: Option<Arc<dyn Any + Send + Sync>>,
    // The labels' page in the panel that added this value.
    page: OnceLock<fn() -> laravel::Result<String>>,
}

impl Barcodes {
    /// Puts Scan in the top bar, which opens the record of the resource `R` whose `column` holds the scanned code. Call
    /// it once for each column. The search takes the records that the user may view and reads the whole text, so give the
    /// column an index:
    ///
    /// ```ignore
    /// Barcodes::default().opens::<OrderResource>(Order::number)
    /// ```
    pub fn opens<R>(mut self, column: impl ModelColumn<R::Model, Value: HoldsValue<String>>) -> Self
    where
        R: ModelResource<Model: Model, User: PanelUser>,
    {
        self.lookups.push(Lookup::new::<R>(column.name()));
        self
    }

    /// Reads a code with the camera of a phone or a computer too, in [`Barcode::input`] and behind Scan. The reader is
    /// WebAssembly, so this adds `'wasm-unsafe-eval'` to the `script-src` of the panel's Content Security Policy.
    ///
    /// The browser gives the camera to a page over HTTPS alone, and to none that answers `Permissions-Policy: camera=()`.
    pub fn camera(mut self) -> Self {
        self.has_camera = true;
        self
    }

    /// Keeps the Scan button and the page of the labels to the users whom `ability` allows. Everyone in the panel has
    /// them by default, since a record and a label ask the resource's own policy.
    pub fn visible_for<U, M>(mut self, ability: impl IntoAbility<U, (), M>) -> Self
    where
        U: PanelUser,
        M: 'static,
    {
        self.visibility = Some(Arc::new(Visibility::<U>::new(ability)));
        self
    }

    pub(crate) fn has_camera(&self) -> bool {
        self.has_camera
    }

    pub(crate) fn lookups(&self) -> &[Lookup] {
        &self.lookups
    }

    pub(crate) fn visibility<U: 'static>(&self) -> Option<&Visibility<U>> {
        self.visibility.as_deref()?.downcast_ref()
    }

    /// The URL of the labels' page in the request's panel and tenant.
    pub(crate) async fn page_url() -> laravel::Result<String> {
        let plugin = halogen::plugin::<Self>().await?;
        match plugin.page.get() {
            Some(url) => url(),
            None => Err(laravel::Error::msg("the panel didn't register the Barcodes plugin")),
        }
    }
}

type Check<U> = dyn for<'a> Fn(&'a U) -> BoxFuture<'a, Access> + Send + Sync;
type Show<U> = dyn Fn(HookRegistration<U, ScanButton>) -> HookRegistration<U, ScanButton> + Send + Sync;

/// What [`Barcodes::visible_for`] says of the page, and of the button, where the panel reads the ability's name.
pub(crate) struct Visibility<U> {
    check: Box<Check<U>>,
    show: Box<Show<U>>,
}

impl<U: PanelUser> Visibility<U> {
    fn new<M: 'static>(ability: impl IntoAbility<U, (), M>) -> Self {
        let (function, _) = ability.into_named();
        Self {
            check: Box::new(move |user| Box::pin(function.check(Some(user), ()))),
            show: Box::new(move |hook| hook.visible_for(ability)),
        }
    }

    pub(crate) fn check<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access> {
        (self.check)(user)
    }
}

impl<U: PanelUser, P: PanelId> Plugin<U, P> for Barcodes {
    const ID: &'static str = "barcodes";
    // The schema version that the bundle in `dist` was built for, which its asset module lists too.
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    const MANIFEST_DIR: Option<&'static str> = Some(env!("CARGO_MANIFEST_DIR"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(BarcodesServiceProvider);
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        self.page.get_or_init(|| LabelsPage::<U>::url_in::<P>);
        let panel = panel
            .asset_module(
                AssetModule::embedded(CustomElements, "barcodes-panel", BUNDLE, "barcodes.js")
                    .components([INPUT, IMAGE, SCAN])
                    .pages([LABELS])
                    .stylesheets(["barcodes.css"])
                    .schema(1),
            )
            .custom_page::<LabelsPage<U>>();
        let panel = if self.has_camera {
            panel.content_security_policy(Directive::ScriptSrc, ["'wasm-unsafe-eval'"])
        } else {
            panel
        };
        if self.lookups.is_empty() {
            return panel;
        }
        panel.render_hook_with::<ScanButton>(RenderHook::TopbarEnd, |hook| {
            let hook = hook.props_with(|_user, _page| async {
                let url = <FindByCode as PageHandler<LabelsPage<U>>>::url_in::<P>()?;
                Ok(ScanProps::new(url))
            });
            match self.visibility::<U>() {
                Some(visibility) => (visibility.show)(hook),
                None => hook,
            }
        })
    }

    async fn boot(&self, panel: &AnyPanel<U>, _config: &()) -> laravel::Result<()> {
        if self.visibility.is_some() && self.visibility::<U>().is_none() {
            return Err(laravel::Error::msg(format!(
                "its `visible_for` takes an ability of another user than the panel `{}`'s",
                panel.id()
            )));
        }
        match self.lookups.iter().find(|lookup| lookup.resource_in(panel).is_none()) {
            Some(lookup) => Err(laravel::Error::msg(format!(
                "its `opens` names `{}`, whose model no resource of the panel `{}` lists by itself, so nothing opens its \
                 records",
                lookup.name,
                panel.id()
            ))),
            None => Ok(()),
        }
    }
}

struct BarcodesServiceProvider;

impl ServiceProvider for BarcodesServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.translations(laravel::embed!("lang"));
    }
}
