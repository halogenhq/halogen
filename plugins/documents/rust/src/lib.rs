//! PDF documents of the application's records in a Halogen panel, such as an order's invoice: one declared type a
//! document, with the actions that open it over the page, email it, make it again and join a selection's in one file,
//! and a Documents page over the files that it keeps. [Spatie's package](spatie_pdf) prints the application's views.
//!
//! ```ignore
//! use halogen_documents::{Document, DocumentDefinition, Documents, EmailDocument, OpenDocument, OpenDocuments};
//!
//! Panel::new(AdminPolicy::view_panel).plugin_with(Documents::default().document::<Invoice>())
//!
//! // In the orders' resource:
//! fn record_actions(actions: Actions<Self>) -> Actions<Self> {
//!     actions.add::<OpenDocument<Invoice>>().add::<EmailDocument<Invoice>>()
//! }
//!
//! fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
//!     actions.add_collection::<OpenDocuments<Invoice>>()
//! }
//! ```
//!
//! The user's type says who sees the Documents page, through [`DocumentsUser`], and each document says who opens the
//! one of a record, through [`Document::authorize`].

mod actions;
mod document;
mod kept;
mod merge;
mod page;
mod policy;
mod registry;
pub mod testing;

use std::sync::Arc;

use halogen::i18n::Label;
use halogen::{Cluster, Panel, PanelId, Placement, Plugin};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::{Providers, ServiceProvider};
pub use spatie_pdf;
use spatie_pdf::drivers::{ChromeConfig, ChromeDriver};
use spatie_pdf::{PdfBuilder, PdfConfig, PdfFactory};

pub use self::actions::{
    EmailDocument, EmailDocuments, EmailInput, KeyInput, OpenDocument, OpenDocuments, RemakeDocument,
};
pub use self::document::{Document, DocumentDefinition};
pub use self::kept::{DocumentSend, KeptDocument, keep, kept, kept_files, remake};
pub use self::page::{
    DocumentFiles, DocumentResource, DocumentRow, EmailKeptDocument, EmailKeptInput, OpenKeptDocument,
};
pub use self::policy::{CheckUser, DocumentsPolicy, DocumentsUser};
use self::registry::{Entry, Registered};

const PDF: &str = "application/pdf";

laravel::db::migrations!(fn migrations = "database/migrations");

/// The plugin's settings, which the deploy sets.
#[derive(Clone, Section)]
pub struct DocumentsConfig {
    /// The disk that keeps the files. It is a private one, since a public disk serves a file to whoever has its
    /// address.
    #[env("DOCUMENTS_DISK", default = "local")]
    pub disk: String,
}

/// The application's documents in the panel, and the Documents page over the files that it keeps.
///
/// Chrome prints them, unless `LARAVEL_PDF_DRIVER` names another of Spatie's drivers.
#[derive(Clone, Default)]
pub struct Documents {
    documents: Vec<Arc<dyn Registered>>,
    placement: Placement,
    pdf: Option<PdfFactory>,
}

impl std::fmt::Debug for Documents {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let documents: Vec<_> = self.documents.iter().map(|document| document.id()).collect();
        formatter
            .debug_struct("Documents")
            .field("documents", &documents)
            .field("placement", &self.placement)
            .field("pdf", &self.pdf)
            .finish()
    }
}

impl Documents {
    /// Names the document `D` on the Documents page, which then emails it, and has `halogen:prune` apply its
    /// [`retention`](DocumentDefinition::retention).
    ///
    /// # Panics
    ///
    /// When another document has the same ID, or the definition misses what it needs, so that the panel fails to
    /// build.
    #[track_caller]
    pub fn document<D: Document>(mut self) -> Self {
        assert!(
            self.document_of(D::ID).is_none(),
            "two documents have the ID `{}`",
            D::ID
        );
        self.documents.push(Arc::new(Entry::<D>::new(document::define::<D>())));
        self
    }

    /// Prints with `pdf` in place of a local Chrome, such as a factory with the application's paper and fonts:
    /// `Documents::default().pdf(PdfFactory::new(PdfBuilder::new(gotenberg).format(Format::A4)))`. The first panel
    /// of the application decides.
    pub fn pdf(mut self, pdf: PdfFactory) -> Self {
        self.pdf = Some(pdf);
        self
    }

    /// Files the Documents page in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.placement = self.placement.cluster::<C>();
        self
    }

    /// Files the Documents page under the application's sidebar `group`.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.placement = self.placement.navigation_group(group);
        self
    }

    pub(crate) fn document_of(&self, id: &str) -> Option<&dyn Registered> {
        self.documents
            .iter()
            .find(|document| document.id() == id)
            .map(AsRef::as_ref)
    }

    // The documents' IDs and labels, for the page's filter.
    pub(crate) fn names(&self) -> Vec<(String, String)> {
        self.documents
            .iter()
            .map(|document| (document.id().to_owned(), document.label().text()))
            .collect()
    }
}

impl<U: DocumentsUser, P: PanelId> Plugin<U, P> for Documents {
    const ID: &'static str = "documents";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = DocumentsConfig;

    fn providers(&self, providers: &mut Providers) {
        let pdf = self.pdf.clone().unwrap_or_else(|| {
            PdfFactory::new(PdfBuilder::new(ChromeDriver::trusted_network(ChromeConfig::default())))
        });
        providers.add(spatie_pdf::service_provider(pdf));
        providers.add(DocumentsServiceProvider {
            prints_with_chrome: self.pdf.is_none(),
        });
    }

    fn register(&self, panel: Panel<U, P>, _config: &DocumentsConfig) -> Panel<U, P> {
        let panel = panel.configured_resource(DocumentResource::<U>::with_configuration(self.placement.clone()));
        let expiring: Vec<_> = self
            .documents
            .iter()
            .filter_map(|document| Some((document.id(), document.retention()?)))
            .collect();
        if expiring.is_empty() {
            return panel;
        }
        panel.on_prune("documents", move || {
            let expiring = expiring.clone();
            async move {
                let mut deleted = 0;
                for (document, retention) in expiring {
                    deleted += kept::prune(document, (laravel::now() - *retention).timestamp()).await?;
                }
                Ok(deleted)
            }
        })
    }
}

/// The plugin's settings, its tables and its words, once for the application, whichever panels add the plugin.
struct DocumentsServiceProvider {
    prints_with_chrome: bool,
}

impl ServiceProvider for DocumentsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        // Spatie's provider reads the browser's own settings for a driver that the configuration names.
        let pdf = config.section_mut::<PdfConfig>();
        if self.prints_with_chrome && pdf.driver.is_none() {
            pdf.driver = Some("chrome".to_owned());
        }
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.instance(DocumentFiles);
        app.translations(laravel::embed!("lang"));
    }
}
