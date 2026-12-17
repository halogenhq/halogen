//! A plugin crate's labels, in the table of a model that the host may choose, as Spatie's tags take the application's
//! tag model: its resource is generic over the host's user and over the label model that the plugin's trait describes,
//! with a hook, a form, a reorderable table, a custom action and a policy over any such model, and its plugin adds the
//! resource for the model that the host names. The host keeps its labels in a table of its own.

use crate::support::User;

mod labels {
    use std::marker::PhantomData;

    use halogen::action::{Actions, DeleteAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{SortDirection, Table, TextColumn};
    use halogen::{Action, ActionDefinition, ActionResult, Input, Panel, PanelId, Plugin};
    use laravel::auth::{Access, Authenticatable};
    use laravel::db::Builder;
    use laravel::model::{Column, Model, model};
    use serde::{Deserialize, Serialize};

    /// What the labels need from the host's user.
    pub trait LabelUser: Authenticatable + Serialize {
        /// Whether the user names, orders and deletes the labels.
        fn manages_labels(&self) -> bool;
    }

    /// A model of labels, the plugin's own or one in a table of the host's.
    pub trait LabelModel: Model<Key = i64> + Send + Sync + 'static {
        const NAME: Column<Self, String>;
        const POSITION: Column<Self, Option<i32>>;

        fn label(&self) -> &str;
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

        fn label(&self) -> &str {
            &self.name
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
                    TextColumn::computed("shown", |label: &L| label.label().to_uppercase()),
                ))
                .default_sort(L::POSITION, SortDirection::Asc)
                .reorderable(L::POSITION)
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<Rename>().add::<DeleteAction>()
        }
    }

    /// Renames a label of any model.
    #[derive(Action)]
    pub struct Rename;

    #[derive(Input, Serialize, Deserialize)]
    pub struct RenameInput {
        pub name: String,
    }

    impl<U: LabelUser, L: LabelModel> Action<LabelResource<U, L>> for Rename {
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

        async fn handle(_label: &mut L, _user: &U, _input: RenameInput) -> laravel::Result<ActionResult> {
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

    fn label(&self) -> &str {
        &self.title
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
