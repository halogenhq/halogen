use halogen::action::{ActionGroup, Actions, ViewAction};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::Operation;
use halogen::schema::PageHeading;
use halogen::store::{Capability, RecordStore};
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::widgets::{WidgetPage, Widgets};
use halogen::{HasColor, HasOptions, Icon, RecordLessPage};
use laravel::OrAbort;
use laravel::feature::{self, AnyFlag, Global};
use laravel::lang;
use serde::Serialize;

use crate::actions::{Forget, ForgetStored, TurnOff, TurnOffFor, TurnOffStored, TurnOn, TurnOnFor, TurnOnStored};
use crate::state::State;
use crate::store::{counts, kept};
use crate::values::ValuesOfFlag;
use crate::{FeatureFlags, FeatureFlagsPolicy, FeatureFlagsUser};

/// A flag that the application defines, with how many stored values are on and off.
#[derive(halogen::Row, Serialize, Clone)]
pub struct Flag {
    /// The name as a URL holds it.
    #[row(key)]
    pub id: String,
    pub name: String,
    /// What the flag can be on for.
    pub scopes: Vec<String>,
    pub state: State,
    /// None where the store lists no values, or the flag has others.
    pub on: Option<u64>,
    pub off: Option<u64>,
    /// Whether the flag can be on for a record that the user picks.
    pub has_holders: bool,
    pub is_changeable: bool,
}

impl Flag {
    /// How many values are stored, or none where nothing tells.
    pub(crate) fn stored(&self) -> Option<u64> {
        Some(self.on? + self.off?)
    }

    pub(crate) fn defined(&self) -> laravel::Result<AnyFlag> {
        feature::find(&self.name).or_abort(404)
    }
}

// Leaves a name such as `new-editor` as it is, and escapes what a URL's segment can't hold.
fn id_of(name: &str) -> String {
    name.bytes().fold(String::new(), |mut id, byte| {
        if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' {
            id.push(char::from(byte));
        } else {
            id.push_str(&format!("~{byte:02X}"));
        }
        id
    })
}

pub(crate) fn flag_of(id: &str) -> Option<AnyFlag> {
    feature::defined().find(|flag| id_of(flag.name()) == id)
}

/// The flags that the application defines, by name. It checks none, which would store a value.
pub struct Flags;

impl<U: FeatureFlagsUser> TableSource<U> for Flags {
    type Row = Flag;

    const SORTABLE: &'static [&'static str] = &["id"];
    const SEARCHABLE: bool = true;

    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<Flag>> {
        let search = query.search.as_deref().unwrap_or_default().to_lowercase();
        let mut defined: Vec<AnyFlag> = feature::defined()
            .filter(|flag| flag.name().to_lowercase().contains(&search))
            .collect();
        defined.sort_by_cached_key(|flag| id_of(flag.name()));
        if let Some((_, SortDirection::Desc)) = query.sort.first() {
            defined.reverse();
        }
        let total = u64::try_from(defined.len())?;
        let page = defined
            .into_iter()
            .skip(usize::try_from(query.offset())?)
            .take(usize::try_from(query.per_page)?)
            .collect();
        Ok(SourcePage {
            rows: read::<U>(page).await?,
            total: Some(total),
        })
    }
}

impl<U: FeatureFlagsUser> RecordStore<U> for Flags {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Exists];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<Flag>> {
        let flag = flag_of(key).into_iter().collect();
        Ok(read::<U>(flag).await?.pop())
    }

    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        Ok(flag_of(key).is_some())
    }
}

async fn read<U: FeatureFlagsUser>(defined: Vec<AnyFlag>) -> laravel::Result<Vec<Flag>> {
    let plugin = halogen::plugin::<FeatureFlags<U>>().await?;
    let panel = halogen::panel::<U>().await?;
    let kept = kept().await?;
    let counted = match &kept.table {
        Some(table) => {
            let names = defined.iter().map(|flag| flag.name().to_owned()).collect();
            Some(counts(table, names).await?)
        }
        None => None,
    };
    let flags = defined.into_iter().map(|flag| {
        let holders = plugin.scope_of(&flag);
        let scopes: Vec<String> = match holders {
            Some(at) => vec![plugin.label(&panel, at)],
            None if flag.is_for::<Global>() => vec![lang::get!("The whole application")],
            None => Vec::new(),
        };
        let counts = counted
            .as_ref()
            .map(|counted| counted.get(flag.name()).copied().unwrap_or_default());
        let state = match counts {
            _ if flag.is_rich() => State::Other,
            Some(counts) => counts.state(),
            None => State::Unknown,
        };
        let counts = counts.filter(|_| state != State::Other);
        Flag {
            id: id_of(flag.name()),
            name: flag.name().to_owned(),
            state,
            on: counts.map(|counts| counts.on),
            off: counts.map(|counts| counts.off),
            has_holders: holders.is_some(),
            is_changeable: kept.outlives_process && state != State::Other && !scopes.is_empty(),
            scopes,
        }
    });
    Ok(flags.collect())
}

#[halogen::resource(
    store = Flags,
    policy = FeatureFlagsPolicy,
    configuration = halogen::Placement,
    slug = "feature-flags",
    model_label = "feature flag",
    plural_model_label = "feature flags",
    navigation_label = "Feature flags",
    record_title_attribute = Flag::name,
    navigation_icon = Icon::Flag,
    navigation_sort = 6,
    without_create_page,
    without_edit_page
)]
impl<U: FeatureFlagsUser> halogen::StoreHooks for FlagResource<U> {
    fn table(table: Table<Flag>) -> Table<Flag> {
        table
            .columns((
                TextColumn::new(Flag::name).label("Flag").searchable(),
                TextColumn::new(Flag::scopes).label("For").placeholder("Unknown"),
                TextColumn::new(Flag::state)
                    .label("State")
                    .badge()
                    .labels(State::options())
                    .colors(State::colors()),
                TextColumn::new(Flag::on).label("On").numeric(0).placeholder("–"),
                TextColumn::new(Flag::off).label("Off").numeric(0).placeholder("–"),
            ))
            .empty_state_heading("No feature flags")
            .empty_state_description("A flag shows here once the application defines it.")
            .empty_state_icon(Icon::Flag)
            .paginated([25, 50, 100])
    }

    fn infolist(infolist: Infolist<Flag>) -> Infolist<Flag> {
        infolist.components((
            TextEntry::new(Flag::state)
                .label("State")
                .badge()
                .labels(State::options())
                .colors(State::colors()),
            TextEntry::new(Flag::scopes).label("For").placeholder("Unknown"),
            TextEntry::new(Flag::on).label("On").numeric(0).placeholder("–"),
            TextEntry::new(Flag::off).label("Off").numeric(0).placeholder("–"),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>()
    }

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<TurnOnFor<U>>()
            .add::<TurnOffFor<U>>()
            .add::<TurnOn<U>>()
            .add::<TurnOff<U>>()
            .add::<Forget<U>>()
            .group(
                ActionGroup::new()
                    .add::<TurnOnStored<U>>()
                    .add::<TurnOffStored<U>>()
                    .add::<ForgetStored<U>>(),
            )
    }

    fn footer_widgets(widgets: Widgets<U>) -> Widgets<U> {
        widgets.add_with::<ValuesOfFlag<U>>(|widget| widget.on(WidgetPage::View))
    }

    async fn page_heading(_page: RecordLessPage, _user: &U) -> laravel::Result<PageHeading> {
        Ok(subheading(kept().await?.notice))
    }

    async fn record_heading(_operation: Operation, flag: &Flag, _user: &U) -> laravel::Result<PageHeading> {
        Ok(subheading(if flag.state == State::Other {
            Some(lang::get!(
                "Its values aren't on or off, so you can see them here and change them in code."
            ))
        } else if flag.scopes.is_empty() {
            Some(lang::get!(
                "You can't change this flag here, because the plugin isn't told whom it's for."
            ))
        } else {
            kept().await?.notice
        }))
    }
}

fn subheading(text: Option<String>) -> PageHeading {
    PageHeading {
        subheading: text,
        ..PageHeading::default()
    }
}
