//! A plugin's resource over a store for each type that the host names, as the parcels of each of its carriers: generic
//! over the host's user and over the carrier, whose own fields its form offers, with an action over both.

use crate::support::User;

mod parcels {
    use std::marker::PhantomData;

    use halogen::action::Actions;
    use halogen::form::{Form, FormData, Select};
    use halogen::store::{Capability, RecordStore, Stored};
    use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
    use halogen::{Action, ActionDefinition, ActionResult, Panel, PanelId, ResourceConfiguration};
    use laravel::auth::{Access, Authenticatable};
    use serde::Serialize;

    pub trait ParcelUser: Authenticatable + Serialize {}

    pub trait Carrier: Send + Sync + 'static {
        const SLUG: &'static str;
        const SERVICES: &'static [&'static str];
    }

    #[derive(Clone, Serialize, halogen::Row)]
    pub struct Parcel {
        #[row(key)]
        pub code: String,
        pub service: String,
    }

    pub struct Parcels<C>(PhantomData<fn() -> C>);

    impl<U: ParcelUser, C: Carrier> TableSource<U> for Parcels<C> {
        type Row = Parcel;

        const SORTABLE: &'static [&'static str] = &["code"];

        async fn records(&self, _query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<Parcel>> {
            Ok(SourcePage::new(Vec::new()).total(0))
        }
    }

    impl<U: ParcelUser, C: Carrier> RecordStore<U> for Parcels<C> {
        const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Update];

        async fn find(&self, _key: &str, _user: &U) -> laravel::Result<Option<Parcel>> {
            Ok(None)
        }

        async fn update(
            &self,
            key: &str,
            _version: Option<&str>,
            data: FormData<Parcel>,
            _user: &U,
        ) -> laravel::Result<Stored<Parcel>> {
            Ok(Stored::Saved(Parcel {
                code: key.to_owned(),
                service: data.get(Parcel::service).unwrap_or_default(),
            }))
        }
    }

    pub struct ParcelPolicy;

    impl ParcelPolicy {
        pub fn view_any<U: ParcelUser>(_user: &U) -> bool {
            true
        }

        pub fn create<U: ParcelUser>(_user: &U) -> bool {
            false
        }

        pub fn update<U: ParcelUser, R>(_user: &U, _parcel: &R) -> bool {
            true
        }

        pub fn delete<U: ParcelUser, R>(_user: &U, _parcel: &R) -> bool {
            false
        }
    }

    #[derive(Default)]
    pub struct Registration(pub &'static str);

    impl ResourceConfiguration for Registration {
        fn slug(&self) -> Option<&str> {
            Some(self.0)
        }
    }

    #[halogen::resource(
        store = Parcels<C>,
        policy = ParcelPolicy,
        configuration = Registration,
        slug = "parcels",
        without_create_page,
        without_view_page
    )]
    impl<U: ParcelUser, C: Carrier> halogen::StoreHooks for ParcelResource<U, C> {
        fn form(form: Form<Parcel>) -> Form<Parcel> {
            form.components((Select::new(Parcel::service).options(C::SERVICES.iter().map(|name| (*name, *name))),))
        }

        fn table(table: Table<Parcel>) -> Table<Parcel> {
            table.columns((TextColumn::new(Parcel::code),))
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<Recall<U, C>>()
        }
    }

    #[derive(Action)]
    pub struct Recall<U, C>(PhantomData<fn() -> (U, C)>);

    impl<U: ParcelUser, C: Carrier> Action for Recall<U, C> {
        type Model = Parcel;
        type User = U;
        type Input = ();

        fn definition(definition: ActionDefinition<Parcel, ()>) -> ActionDefinition<Parcel, ()> {
            definition.label("Recall")
        }

        async fn authorize(user: &U, parcel: &Parcel) -> laravel::Result<Access> {
            Ok(ParcelPolicy::update(user, parcel).into())
        }

        async fn handle(_parcel: &mut Parcel, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }

    pub fn add<U: ParcelUser, P: PanelId, C: Carrier>(panel: Panel<U, P>) -> Panel<U, P> {
        panel.configured_resource(ParcelResource::<U, C>::with_configuration(Registration(C::SLUG)))
    }
}

impl parcels::ParcelUser for User {}

struct Road;

impl parcels::Carrier for Road {
    const SLUG: &'static str = "road-parcels";
    const SERVICES: &'static [&'static str] = &["standard", "express"];
}

struct Rail;

impl parcels::Carrier for Rail {
    const SLUG: &'static str = "rail-parcels";
    const SERVICES: &'static [&'static str] = &["bulk"];
}

fn implements<R: halogen::ModelResource<User = User>>() {}

#[test]
fn a_plugin_lists_a_store_for_each_type_that_the_host_names() {
    implements::<parcels::ParcelResource<User, Road>>();
    let panel = halogen::Panel::<User>::new(halogen::any_user);
    let _ = parcels::add::<_, _, Rail>(parcels::add::<_, _, Road>(panel));
}
