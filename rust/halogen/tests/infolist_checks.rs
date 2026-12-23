//! What the boot refuses of a View page and of a select's shorter create form, which would only fail once a user
//! opens the page or saves the record. The Forge has none of these mistakes.

use halogen::Action;
use halogen::entries::{FileEntry, ImageEntry, Infolist, SparklineEntry, TextEntry};
use halogen::form::{Form, Select, TextInput};
use halogen::table::{ImageColumn, Table, TextColumn};
use halogen::{Panel, any_user};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

pub mod support;

use support::renderer::Fixture;
use support::{User, boot_report};

#[model]
pub struct Shelf {
    pub id: i64,
    pub name: String,
    pub photo: String,
    #[has_many]
    pub tomes: HasMany<Tome>,
}

#[model]
pub struct Tome {
    pub id: i64,
    pub title: String,
    pub shelf_id: i64,
    pub bought_at: Timestamp,
    #[belongs_to]
    pub shelf: BelongsTo<Shelf>,
}

macro_rules! open_policy {
    ($policy:ident, $model:ty) => {
        pub struct $policy;

        impl $policy {
            pub fn view_any(_user: &User) -> bool {
                true
            }

            pub fn view(_user: &User, _record: &$model) -> bool {
                true
            }

            pub fn create(_user: &User) -> bool {
                true
            }

            pub fn update(_user: &User, _record: &$model) -> bool {
                true
            }

            pub fn delete(_user: &User, _record: &$model) -> bool {
                true
            }
        }
    };
}

open_policy!(ShelfPolicy, Shelf);
open_policy!(TomePolicy, Tome);

#[derive(Action)]
pub struct Dust;

#[halogen::resource(model = Shelf, policy = ShelfPolicy, user = User)]
impl halogen::ResourceHooks for ShelfResource {
    fn form(form: Form<Shelf>) -> Form<Shelf> {
        form.components((
            TextInput::new(Shelf::name).required(),
            TextInput::new(Shelf::photo).required(),
        ))
    }

    fn table(table: Table<Shelf>) -> Table<Shelf> {
        table
            .columns((
                TextColumn::new(Shelf::name),
                ImageColumn::new(Shelf::photo).alt("The shelf").openable(),
            ))
            .expand(Infolist::new().components((FileEntry::new(Shelf::photo).disk("public"),)))
    }

    fn infolist(infolist: Infolist<Shelf>) -> Infolist<Shelf> {
        infolist.components((
            TextEntry::new(Shelf::name).suffix_action::<Dust>(),
            ImageEntry::new(Shelf::photo).alt("The shelf").check_file_existence(),
            FileEntry::new(Shelf::photo).disk("public"),
            SparklineEntry::trend(Shelf::tomes, Tome::bought_at),
            SparklineEntry::trend(Shelf::tomes, Tome::bought_at).max(Tome::id),
        ))
    }
}

#[halogen::resource(model = Tome, policy = TomePolicy, user = User)]
impl halogen::ResourceHooks for TomeResource {
    fn form(form: Form<Tome>) -> Form<Tome> {
        form.components((
            TextInput::new(Tome::title).required(),
            Select::relationship(Tome::shelf_id, Shelf::name)
                .required()
                .create_option_form_with(|form: Form<Shelf>| {
                    form.components((TextInput::new(Shelf::name).required(),))
                }),
        ))
    }

    fn table(table: Table<Tome>) -> Table<Tome> {
        table.columns((TextColumn::new(Tome::title), TextColumn::new(Tome::title)))
    }
}

#[test]
fn the_boot_refuses_what_would_fail_once_a_user_opens_the_page() {
    let report = boot_report(
        &Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<ShelfResource>()
            .resource::<TomeResource>(),
    );
    for problem in [
        "the `name` entry's suffix action `dust` isn't one of the resource's record actions: add it to \
         `record_actions` or `view_header_actions`",
        "the `photo` entry checks its images' files, which it reads from no disk: add `disk(..)`",
        "the infolist has two entries of `photo`, one of which opens its files: keep one",
        "`photo` column opens its images' files, which it reads from no disk: add `disk(..)`",
        "row expansion opens the files of its `photo` entry: open them on the View page",
        "the infolist has two sparklines of `tomes_trend_bought_at`: keep one",
        "it leaves out `photo`, whose column the model requires and the resource's own form fills on a create",
        "table has two columns named `title`: keep one",
    ] {
        assert!(report.contains(problem), "{problem}\n\n{report}");
    }
}
