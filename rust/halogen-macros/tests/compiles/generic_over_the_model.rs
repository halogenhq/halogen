//! A plugin crate's labels, in the table of a model that the host may choose, as Spatie's tags take the application's
//! tag model: its resource is generic over the host's user and over the label model that the plugin's trait describes,
//! with a form, a reorderable table, a custom action and a policy over any such model, and writes through the trait,
//! which the host implements with its model's own API. Its plugin adds the resource for the model that the host
//! names, so the host keeps its labels in a table of its own.

use crate::support::User;

mod labels {
    use std::marker::PhantomData;

    use halogen::action::{Actions, DeleteAction};
    use halogen::form::{Form, FormData, TextInput};
    use halogen::table::{SortDirection, Table, TextColumn};
    use halogen::{Action, ActionDefinition, ActionResult, Input, Panel, PanelId, Plugin};
    use laravel::auth::{Access, Authenticatable};
    use laravel::db::Builder;
    use laravel::model::{Column, Model, model};
    use laravel::routing::RouteModel;
    use serde::{Deserialize, Serialize};

    /// What the labels need from the host's user.
    pub trait LabelUser: Authenticatable + Serialize {
        /// Whether the user names, orders and deletes the labels.
        fn manages_labels(&self) -> bool;
    }

    /// A model of labels, the plugin's own or one in a table of the host's, which reaches the model's own API.
    pub trait LabelModel: Model<Key = i64> + RouteModel<Key = i64> + Serialize {
        const NAME: Column<Self, String>;
        const POSITION: Column<Self, Option<i32>>;

        fn query() -> Builder<Self>;

        fn create_label(name: String) -> impl Future<Output = laravel::Result<Self>> + Send;

        fn rename(&mut self, name: String) -> impl Future<Output = laravel::Result<()>> + Send;

        fn delete(self) -> impl Future<Output = laravel::Result<()>> + Send;
    }

    #[model(table = "labels")]
    pub struct Label {
        pub id: i64,
        pub name: String,
        pub position: Option<i32>,
    }

    impl LabelModel for Label {
        const NAME: Column<Self, String> = Label::name;
        const POSITION: Column<Self, Option<i32>> = Label::position;

        fn query() -> Builder<Self> {
            Label::query()
        }

        async fn create_label(name: String) -> laravel::Result<Self> {
            Label::create().name(name).await
        }

        async fn rename(&mut self, name: String) -> laravel::Result<()> {
            self.update().name(name).await
        }

        fn delete(self) -> impl Future<Output = laravel::Result<()>> + Send {
            Label::delete(self)
        }
    }

    /// Who manages the labels, of whichever model.
    pub struct LabelPolicy;

    impl LabelPolicy {
        pub fn view_any<U: LabelUser>(_user: &U) -> bool {
            true
        }

        pub fn create<U: LabelUser>(user: &U) -> bool {
            user.manages_labels()
        }

        pub fn update<U: LabelUser, L>(user: &U, _label: &L) -> bool {
            user.manages_labels()
        }

        pub fn delete<U: LabelUser, L>(user: &U, _label: &L) -> Access {
            if user.manages_labels() {
                Access::allow()
            } else {
                Access::deny("The editors keep the labels.")
            }
        }

        pub fn reorder<U: LabelUser>(user: &U) -> bool {
            user.manages_labels()
        }
    }

    #[halogen::resource(model = L, policy = LabelPolicy, record_title_attribute = L::NAME)]
    impl<U: LabelUser, L: LabelModel> halogen::ResourceHooks for LabelResource<U, L> {
        fn query(query: Builder<L>, _user: Option<&U>, _: &()) -> Builder<L> {
            query
        }

        fn form(form: Form<L>) -> Form<L> {
            form.components((TextInput::new(L::NAME).required().max_length(64),))
        }

        fn table(table: Table<L>) -> Table<L> {
            table
                .columns((
                    TextColumn::new(L::NAME).searchable(),
                    TextColumn::computed("shown", |label: &L| L::NAME.get(label).to_uppercase()),
                ))
                .default_sort(L::POSITION, SortDirection::Asc)
                .reorderable(L::POSITION)
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<Rename<U, L>>().add::<DeleteAction>()
        }

        async fn after_reorder(labels: &[L], _user: &U) -> laravel::Result<()> {
            let _ = labels.iter().map(|label| L::POSITION.get(label));
            Ok(())
        }

        async fn create_record(data: FormData<L>, _input: &(), _user: &U) -> laravel::Result<L> {
            L::create_label(data.get(L::NAME).unwrap_or_default()).await
        }

        async fn save_record(mut label: L, data: FormData<L>, _input: &(), _user: &U) -> laravel::Result<L> {
            if let Some(name) = data.get(L::NAME) {
                label.rename(name).await?;
            }
            Ok(label)
        }
    }

    /// Renames a label of any model.
    #[derive(Action)]
    pub struct Rename<U, L>(PhantomData<fn() -> (U, L)>);

    #[derive(Input, Serialize, Deserialize)]
    pub struct RenameInput {
        pub name: String,
    }

    impl<U: LabelUser, L: LabelModel> Action for Rename<U, L> {
        type Model = L;
        type User = U;
        type Input = RenameInput;

        fn definition(definition: ActionDefinition<L, RenameInput>) -> ActionDefinition<L, RenameInput> {
            definition.label("Rename")
        }

        async fn authorize(user: &U, _label: &L) -> laravel::Result<Access> {
            Ok(if user.manages_labels() {
                Access::allow()
            } else {
                Access::deny("The editors keep the labels.")
            })
        }

        async fn handle(label: &mut L, _user: &U, input: RenameInput) -> laravel::Result<ActionResult> {
            label.rename(input.name).await?;
            Ok(ActionResult::success("Renamed."))
        }
    }

    /// The plugin, over the plugin's own model unless the host names its own.
    pub struct Labels<L = Label>(PhantomData<fn() -> L>);

    impl<L> Default for Labels<L> {
        fn default() -> Self {
            Self(PhantomData)
        }
    }

    impl<U: LabelUser, P: PanelId, L: LabelModel> Plugin<U, P> for Labels<L> {
        const ID: &'static str = "labels";
        const SCHEMA: u32 = 1;
        type Config = ();

        fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
            panel.resource::<LabelResource<U, L>>()
        }
    }
}

/// The host's labels, in a table of its own beside one of the same name that the plugin's model would take.
#[laravel::model::model(table = "topics")]
pub struct Topic {
    pub id: i64,
    pub title: String,
    pub sort: Option<i32>,
}

impl labels::LabelModel for Topic {
    const NAME: laravel::model::Column<Self, String> = Topic::title;
    const POSITION: laravel::model::Column<Self, Option<i32>> = Topic::sort;

    fn query() -> laravel::db::Builder<Self> {
        Topic::query()
    }

    async fn create_label(name: String) -> laravel::Result<Self> {
        Topic::create().title(name).await
    }

    async fn rename(&mut self, name: String) -> laravel::Result<()> {
        self.update().title(name).await
    }

    fn delete(self) -> impl Future<Output = laravel::Result<()>> + Send {
        Topic::delete(self)
    }
}

impl labels::LabelUser for User {
    fn manages_labels(&self) -> bool {
        self.id == 1
    }
}

fn implements<R: halogen::ModelResource<User = User>>() {}

#[test]
fn a_plugin_takes_any_user_and_any_model_of_its_traits() {
    implements::<labels::LabelResource<User, labels::Label>>();
    implements::<labels::LabelResource<User, Topic>>();
    let _ = halogen::Panel::<User>::new(halogen::any_user).plugin::<labels::Labels>();
    let _ = halogen::Panel::<User>::new(halogen::any_user).plugin::<labels::Labels<Topic>>();
}
