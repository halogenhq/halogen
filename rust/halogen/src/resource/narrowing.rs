use std::fmt;

use super::engine::query::ModelQuery;
use super::{Narrow, RecordOptions};
use crate::entries::PrivateFiles;
use crate::table::{LazyStates, TableSpec};

/// What a table widget keeps of its resource's list: the records that its query narrows the list's
/// to, within the resource's query scope, and at most how many it reads, on one page without a pager.
/// The list itself narrows nothing, but to reload the rows of some of its records. A relationship
/// select's table keeps the records that the select offers. A client outside the panel's pages reads
/// the list without the columns that its interface keeps out.
#[derive(Default)]
pub struct Narrowing {
    query: Option<Narrow>,
    limit: Option<u64>,
    of_widget: bool,
    lazy_states: LazyStates,
    keys: Option<Vec<String>>,
    withheld: Vec<&'static str>,
    max_per_page: Option<u64>,
    page_size: Option<u64>,
    interface: Option<crate::records::Interface>,
    client_summaries: bool,
    is_counted: bool,
    moves_in_tree: bool,
    choices: Option<Choices>,
}

pub(crate) struct Choices {
    pub(crate) options: RecordOptions,
    // The records that a relation manager may link, as `options` narrow them.
    pub(crate) linkable: Option<ModelQuery>,
}

impl Narrowing {
    pub(crate) fn new(query: Option<Narrow>, limit: Option<u64>) -> Self {
        Self {
            query,
            limit,
            of_widget: true,
            lazy_states: LazyStates::Inline,
            keys: None,
            withheld: Vec::new(),
            max_per_page: None,
            page_size: None,
            interface: None,
            client_summaries: false,
            is_counted: false,
            moves_in_tree: false,
            choices: None,
        }
    }

    /// Offers a page of `size` records beside those that the table does.
    pub(crate) fn with_page_size(mut self, size: Option<u64>) -> Self {
        self.page_size = size;
        self
    }

    /// Keeps the records that a relationship select offers, as `options` narrow them, whose options the
    /// list then gives beside them.
    pub fn of_choices(options: RecordOptions) -> Self {
        Self {
            lazy_states: LazyStates::Inline,
            choices: Some(Choices {
                options,
                linkable: None,
            }),
            ..Self::default()
        }
    }

    /// Keeps the records of `linkable`, those that a relation manager's Attach or Associate may link,
    /// whose options, as `options` label them, the list then gives beside them.
    pub fn of_linkable(options: RecordOptions, linkable: ModelQuery) -> Self {
        Self {
            lazy_states: LazyStates::Inline,
            choices: Some(Choices {
                options,
                linkable: Some(linkable),
            }),
            ..Self::default()
        }
    }

    pub(crate) fn choices(&self) -> Option<&Choices> {
        self.choices.as_ref()
    }

    /// Whether it reads the records for a select or a widget, whose page names no parent of a nested resource.
    pub(crate) fn names_no_parent(&self) -> bool {
        self.of_widget || self.choices.is_some()
    }

    /// Whether it reads the page of a list as the list lays it out, rather than some records for another use.
    pub(crate) fn is_of_page(&self) -> bool {
        !self.of_widget && self.lays_out()
    }

    /// Whether it reads the page of a list or of a widget as its query lays it out.
    pub(crate) fn lays_out(&self) -> bool {
        self.limit.is_none() && self.keys.is_none() && self.choices.is_none() && self.interface.is_none()
    }

    pub(crate) fn of_list(lazy_states: LazyStates) -> Self {
        Self {
            lazy_states,
            ..Self::default()
        }
    }

    // Within the resource's query scope and the trash filter's choice, whatever the list's search, other filters and
    // tab.
    pub(crate) fn of_rows(keys: Vec<String>, lazy_states: LazyStates) -> Self {
        Self {
            lazy_states,
            keys: Some(keys),
            ..Self::default()
        }
    }

    pub(crate) fn of_client(
        interface: crate::records::Interface,
        withheld: Vec<&'static str>,
        max_per_page: u64,
    ) -> Self {
        Self {
            withheld,
            max_per_page: Some(max_per_page),
            interface: Some(interface),
            ..Self::default()
        }
    }

    /// Whether page links carry the request's query. HTTP API clients follow the links, while
    /// the panel keeps its own query and MCP carries it in an encrypted cursor.
    pub fn should_keep_query_string(&self) -> bool {
        self.interface == Some(crate::records::Interface::Api)
    }

    /// How the list shows its images: a program reads the path of a private one, and the HTTP API, whose answer gives
    /// addresses in their place, that of every one.
    pub(crate) fn files(&self) -> PrivateFiles {
        match self.interface {
            None => PrivateFiles::Links,
            Some(crate::records::Interface::Api) => PrivateFiles::EveryPath,
            Some(_) => PrivateFiles::Paths,
        }
    }

    /// The size of the page that a request for `asked` records reads of `table`: one that it offers, or for a client,
    /// as many as it asks for up to its most.
    pub(crate) fn per_page(&self, table: &TableSpec, asked: Option<u64>) -> u64 {
        match self.max_per_page {
            Some(most) => asked.unwrap_or_else(|| table.per_page(None)).clamp(1, most),
            None => match asked {
                Some(size) if self.page_size == asked => size,
                _ => table.per_page(asked),
            },
        }
    }

    /// The model columns that the list withholds whoever reads it, as
    /// [`Table::withholding`](crate::table::Table::withholding) leaves them out.
    pub fn withheld(&self) -> &[&'static str] {
        &self.withheld
    }

    // `query`, a query of the resource's model, narrowed.
    pub(crate) fn narrow(&self, query: ModelQuery) -> ModelQuery {
        match &self.query {
            Some(narrow) => narrow(query),
            None => query,
        }
    }

    /// At most how many records the list reads, on one page without a pager.
    pub fn limit(&self) -> Option<u64> {
        self.limit
    }

    /// The route keys of the records whose rows the list reads alone, if it reads only those.
    pub fn keys(&self) -> Option<&[String]> {
        self.keys.as_deref()
    }

    pub(crate) fn summarizing(mut self) -> Self {
        self.client_summaries = true;
        self
    }

    /// Counts the records that match, however the list pages them.
    pub(crate) fn counting(mut self) -> Self {
        self.is_counted = true;
        self
    }

    /// Tells the version of each record, which a move in the table's tree sends.
    pub(crate) fn moving_in_tree(mut self) -> Self {
        self.moves_in_tree = true;
        self
    }

    pub(crate) fn moves_in_tree(&self) -> bool {
        self.moves_in_tree
    }

    pub(crate) fn is_counted(&self) -> bool {
        self.is_counted
    }

    /// Whether the list reads the summaries of its page and groups, or for a table widget, of its page and all
    /// its records: a select's table shows none, a client only when it asks for them, a page that asks for the
    /// lazy columns' values alone reads nothing else, and neither does a reload of some rows.
    pub fn should_summarize(&self) -> bool {
        self.choices.is_none()
            && (self.interface.is_none() || self.client_summaries)
            && self.lazy_states != LazyStates::Loaded
            && self.keys.is_none()
    }

    /// Where the list's rows find the values of the table's lazy columns.
    pub fn lazy_states(&self) -> LazyStates {
        self.lazy_states
    }

    // A select's table, a relation manager and a table widget ask for no values later. A program reads none.
    pub(crate) fn carries_loaded_columns(&self) -> bool {
        self.lazy_states == LazyStates::Inline && self.interface.is_none()
    }

    /// Whether the list is a table widget's, whose summaries cover all its records with its page's, and
    /// which shows no groups.
    pub fn is_of_widget(&self) -> bool {
        self.of_widget
    }
}

impl fmt::Debug for Narrowing {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Narrowing")
            .field("query", &self.query.is_some())
            .field("limit", &self.limit)
            .field("of_widget", &self.of_widget)
            .field("lazy_states", &self.lazy_states)
            .field("keys", &self.keys)
            .field("withheld", &self.withheld)
            .field("max_per_page", &self.max_per_page)
            .field("page_size", &self.page_size)
            .field("interface", &self.interface)
            .field("client_summaries", &self.client_summaries)
            .field("is_counted", &self.is_counted)
            .field("moves_in_tree", &self.moves_in_tree)
            .field("choices", &self.choices.as_ref().map(|choices| &choices.options))
            .finish()
    }
}
