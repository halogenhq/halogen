use std::marker::PhantomData;

use halogen::action::{ActionDefinition, ActionName, ActionResult, BulkCollectionAction};
use halogen::custom::{CustomPage, PageHandlers};
use halogen::i18n::Label;
use halogen::schema::Width;
use halogen::{Icon, PanelPage, PanelUser};
use laravel::auth::Access;
use laravel::http::Query;
use laravel::time::ToSpan;
use laravel::{cache, lang};
use serde::{Deserialize, Serialize};

use crate::barcode::{Code, ImageProps};
use crate::scan::FindByCode;
use crate::{Barcode, Barcodes, LABELS, LabelSize};

/// How many records one run of the action takes.
const MOST_RECORDS: usize = 1000;
/// How many labels the browser draws at most.
const MOST_LABELS: u32 = 2000;
const TOKEN_LENGTH: usize = 40;

type Read<M, T> = Box<dyn Fn(&M) -> T + Send + Sync>;

/// What [`PrintLabels`] puts on the label of a record of the model `M`, and the papers that it offers.
pub struct Labels<M> {
    code: Code<M>,
    image: ImageProps,
    text: Option<Read<M, String>>,
    copies: Option<Read<M, i64>>,
    sizes: Vec<LabelSize>,
}

impl<M: 'static> Labels<M> {
    /// Labels that hold `barcode`, on [`LabelSize::avery_l7160`] or [`LabelSize::avery_5160`].
    pub fn new<V>(barcode: Barcode<M, V>) -> Self {
        let (_, code, image) = barcode.drawn();
        Self {
            code,
            image,
            text: None,
            copies: None,
            sizes: vec![LabelSize::avery_l7160(), LabelSize::avery_5160()],
        }
    }

    /// The line above the code, such as the product's name.
    pub fn text_with(mut self, text: impl Fn(&M) -> String + Send + Sync + 'static) -> Self {
        self.text = Some(Box::new(text));
        self
    }

    /// How many labels a record needs, such as one for each unit in stock. The page then offers one of each too.
    pub fn copies_with<N: Into<i64>>(mut self, copies: impl Fn(&M) -> N + Send + Sync + 'static) -> Self {
        self.copies = Some(Box::new(move |record| copies(record).into()));
        self
    }

    /// The papers to choose from, the first one at the start.
    ///
    /// # Panics
    ///
    /// Without a size, and when the labels of one don't fit on its paper.
    #[track_caller]
    pub fn sizes(mut self, sizes: impl IntoIterator<Item = LabelSize>) -> Self {
        self.sizes = sizes.into_iter().collect();
        assert!(!self.sizes.is_empty(), "the labels have no size");
        for size in &self.sizes {
            if let Some(problem) = size.problem() {
                panic!("the label size `{}` {problem}", size.name);
            }
        }
        self
    }

    // A record without a code that fits its format has no label.
    fn of(&self, records: &[M]) -> LabelsContent {
        let labels: Vec<LabelContent> = records.iter().filter_map(|record| self.label_of(record)).collect();
        LabelsContent {
            image: self.image,
            skipped: records.len() - labels.len(),
            labels,
            has_quantities: self.copies.is_some(),
            sizes: self.sizes.clone(),
            most_labels: MOST_LABELS,
        }
    }

    fn label_of(&self, record: &M) -> Option<LabelContent> {
        let code = (self.code)(record);
        if code.is_empty() || self.image.format.problem(&code).is_some() {
            return None;
        }
        let text = self.text.as_ref().map(|text| text(record).trim().to_owned());
        Some(LabelContent {
            code,
            text: text.filter(|text| !text.is_empty()),
            quantity: self.copies.as_ref().map_or(1, |copies| copies(record).max(0)),
        })
    }
}

/// The labels that a table prints for its selected records. Derive the action's name:
///
/// ```ignore
/// #[derive(halogen::Action)]
/// pub struct PrintProductLabels;
///
/// impl BarcodeLabels for PrintProductLabels {
///     type Model = Product;
///     type User = User;
///
///     fn labels() -> Labels<Product> {
///         Labels::new(barcode()).text_with(|product| product.name.clone())
///     }
///
///     async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
///         Ability::check(ProductPolicy::view, Some(user), product).await
///     }
/// }
/// ```
pub trait BarcodeLabels: ActionName + Send + Sync + 'static {
    /// The model whose records have the labels.
    type Model: Send + Sync + 'static;
    /// The panel's user.
    type User: PanelUser;

    /// What a label holds, and the papers.
    fn labels() -> Labels<Self::Model>;

    /// The text of the action's button, "Print labels" unless the table prints two kinds.
    fn label() -> Label {
        "Print labels".into()
    }

    /// Whether `user` may print the label of `record`.
    fn authorize(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<Access>> + Send;
}

/// The bulk action that opens the labels `L` of the selected records on a page that prints them:
///
/// ```ignore
/// toolbar.add_collection::<PrintLabels<PrintProductLabels>>()
/// ```
pub struct PrintLabels<L>(PhantomData<fn() -> L>);

impl<L: ActionName> ActionName for PrintLabels<L> {
    const NAME: &'static str = L::NAME;
    const OWNER: &'static str = L::OWNER;
}

impl<L: BarcodeLabels> BulkCollectionAction for PrintLabels<L> {
    type Model = L::Model;
    type User = L::User;
    type Input = ();

    fn definition(definition: ActionDefinition<L::Model, ()>) -> ActionDefinition<L::Model, ()> {
        // A size that doesn't fit stops the boot here, and not the first who prints.
        let _ = L::labels();
        definition
            .label(L::label())
            .past_label("Printed labels")
            .icon(Icon::Printer)
    }

    fn authorize(user: &L::User, record: &L::Model) -> impl Future<Output = laravel::Result<Access>> + Send {
        L::authorize(user, record)
    }

    async fn handle(records: &mut [L::Model], user: &L::User, _input: &()) -> laravel::Result<ActionResult> {
        if records.len() > MOST_RECORDS {
            return Ok(ActionResult::danger(lang::get!(
                "Choose at most :count records.",
                count = MOST_RECORDS
            )));
        }
        let content = L::labels().of(records);
        if content.labels.is_empty() {
            return Ok(ActionResult::danger(lang::get!(
                "None of these records has a code that fits."
            )));
        }
        let page = Barcodes::page_url().await?;
        let token = laravel::str::random(TOKEN_LENGTH);
        let kept = KeptLabels {
            owner: owner_of(user, &page)?,
            content,
        };
        cache::put(&key_of(&token), kept, 1.hour()).await?;
        Ok(ActionResult::none().redirect(format!("{page}?labels={token}")))
    }
}

/// The labels of one run, for whoever ran it.
#[derive(Serialize, Deserialize)]
struct KeptLabels {
    owner: String,
    content: LabelsContent,
}

fn key_of(token: &str) -> String {
    format!("halogen-barcodes.labels.{token}")
}

// The page's URL is the panel's and the tenant's own, so the token of someone else or of another tenant opens nothing.
fn owner_of<U: PanelUser>(user: &U, page: &str) -> laravel::Result<String> {
    Ok(serde_json::to_string(&(page, user.auth_id()))?)
}

/// Shows the sheets of labels that the action leads to, and has the search of a scanned code as its handler.
pub(crate) struct LabelsPage<U>(PhantomData<fn() -> U>);

impl<U: PanelUser> PanelPage for LabelsPage<U> {
    type User = U;
    const SLUG: &'static str = "barcodes";
    const SHOULD_REGISTER_NAVIGATION: bool = false;

    fn title() -> Label {
        "Print labels".into()
    }
}

#[laravel::query]
pub(crate) struct LabelsQuery {
    labels: Option<String>,
}

impl<U: PanelUser> CustomPage for LabelsPage<U> {
    type Props = LabelsProps;
    type Query = Query<LabelsQuery>;

    const COMPONENT: &'static str = LABELS;
    const MAX_CONTENT_WIDTH: Option<Width> = Some(Width::Full);
    const OWNER: &'static str = "LabelsPage";

    async fn authorize(user: &U) -> laravel::Result<Access> {
        let plugin = halogen::plugin::<Barcodes>().await?;
        match plugin.visibility::<U>() {
            Some(visibility) => visibility.check(user).await,
            None => Ok(Access::allow()),
        }
    }

    async fn props(user: &U, Query(query): Query<LabelsQuery>) -> laravel::Result<LabelsProps> {
        let token = query.labels.unwrap_or_default();
        if token.len() != TOKEN_LENGTH {
            return Err(laravel::abort(404));
        }
        let owner = owner_of(user, &Barcodes::page_url().await?)?;
        let kept = cache::get::<KeptLabels>(&key_of(&token)).await?;
        match kept.filter(|kept| kept.owner == owner) {
            Some(kept) => Ok(LabelsProps {
                content: kept.content,
                words: LabelWords::new(),
            }),
            None => Err(laravel::abort(404)),
        }
    }

    fn handlers(handlers: PageHandlers<Self>) -> PageHandlers<Self> {
        handlers.add::<FindByCode>()
    }
}

#[derive(Serialize)]
pub(crate) struct LabelsProps {
    #[serde(flatten)]
    content: LabelsContent,
    words: LabelWords,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LabelsContent {
    #[serde(flatten)]
    image: ImageProps,
    labels: Vec<LabelContent>,
    has_quantities: bool,
    skipped: usize,
    sizes: Vec<LabelSize>,
    most_labels: u32,
}

#[derive(Serialize, Deserialize)]
struct LabelContent {
    code: String,
    text: Option<String>,
    quantity: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LabelWords {
    paper: String,
    copies: String,
    by_quantity: String,
    one_of_each: String,
    start: String,
    print: String,
    labels: String,
    sheets: String,
    too_many: String,
    skipped: String,
    scale: String,
    preview: String,
}

impl LabelWords {
    fn new() -> Self {
        Self {
            paper: lang::get!("Paper"),
            copies: lang::get!("Copies"),
            by_quantity: lang::get!("By quantity"),
            one_of_each: lang::get!("One of each"),
            start: lang::get!("Start at label"),
            print: lang::get!("Print"),
            labels: lang::get!(":count label|:count labels"),
            sheets: lang::get!(":count sheet|:count sheets"),
            too_many: lang::get!("The browser prints at most :count labels at once. Choose fewer copies or records."),
            skipped: lang::get!(
                ":count record has no code that fits, so it has no label.|:count records have no code that fits, so they have no labels."
            ),
            scale: lang::get!("In the print window, choose the same paper and keep the scale at 100%."),
            preview: lang::get!("Preview of the sheets"),
        }
    }
}
