// The full resource that measure.sh adds to the Forge's library: the posts with Halogen's features, and none of the
// Forge's own actions, pages, managers or catalog keys, which are typed by their resource or change with the Forge, so
// that it compiles on an older commit too.

use std::time::Duration;

use halogen::action::{Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction};
use halogen::entries::{IconEntry, Infolist, TextEntry};
use halogen::export::{ExportAction, ExportColumn};
use halogen::form::{
    DatePicker, DateTimePicker, Form, Grid, Operation, RichEditor, Section, Select, TextInput, Textarea, Toggle,
    ToggleButtons, field,
};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{DateFilter, SelectFilter, Sum, Table, TernaryFilter, TextColumn, ToggleColumn};
use halogen::{HasColor, HasOptions, Width};

use crate::models::{Category, Post, PostPolicy, Publication, Stage, Tag, User, Visibility};

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    tenant = Publication,
    tenant_ownership_relationship = Post::publication_id,
    version = Post::lock_version,
    navigation = false,
    record_title_attribute = Post::title,
    max_content_width = Width::Full,
    autosave = Duration::from_secs(5),
    globally_searchable_attributes = [Post::title, Post::excerpt]
)]
impl halogen::ResourceHooks for MeasuredPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            Section::new("Content").schema((
                Select::relationship(Post::user_id, User::name)
                    .hidden_on(Operation::Create)
                    .read_only(),
                TextInput::new(Post::title).required().max_length(255),
                Grid::new().schema((
                    ToggleButtons::new(Post::stage)
                        .options(Stage::options())
                        .colors(Stage::colors())
                        .default(Stage::Draft),
                    Select::belongs_to_many(Post::tags, Tag::name),
                )),
                Select::relationship(Post::category_id, Category::name),
                Select::relationship(Post::reviewer_id, User::name)
                    .searchable_columns([User::name, User::email])
                    .visible_when(field(Post::stage).is_in(["in_review", "ready"])),
                Textarea::new(Post::excerpt).rows(3).max_length(500).required_if(Post::stage, Stage::Ready),
                RichEditor::new(Post::content),
            )),
            Section::new("Publishing").schema((
                Toggle::new(Post::published),
                DateTimePicker::new(Post::published_at),
                DatePicker::new(Post::expires_on),
                Select::new(Post::visibility).options(Visibility::options()),
                Toggle::new(Post::comments_enabled),
                TextInput::new(Post::reading_time).integer().min_value(1),
                TextInput::new(Post::fee).integer(),
            )),
        ))
    }

    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist.components((
            TextEntry::new(Post::title),
            TextEntry::relationship(Post::user, User::name),
            TextEntry::new(Post::stage).badge().labels(Stage::options()).colors(Stage::colors()),
            TextEntry::relationship(Post::tags, Tag::handle).badge().prefix("#"),
            IconEntry::new(Post::published).boolean(),
            TextEntry::new(Post::published_at).date_time(),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::title).description(Post::excerpt).sortable().searchable(),
                TextColumn::new(Post::stage).badge().labels(Stage::options()).colors(Stage::colors()),
                TextColumn::relationship(Post::user, User::name)
                    .sortable()
                    .searchable(),
                TextColumn::relationship(Post::category, Category::name),
                TextColumn::new(Post::published_at).date_time().sortable(),
                ToggleColumn::new(Post::featured),
                TextColumn::new(Post::fee).money("VND").summarize(Sum::new()),
                TextColumn::count(Post::comments),
            ))
            .filters((
                TernaryFilter::new(Post::published),
                SelectFilter::new(Post::stage).enum_options().multiple(),
                SelectFilter::relationship(Post::category, Category::name).preload(),
                DateFilter::new(Post::published_at),
            ))
    }

    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action.columns((
            ExportColumn::new(Post::canonical_url),
            ExportColumn::relationship(Post::tags, Tag::name).separator("; "),
        ))
    }

    fn import(action: ImportAction<Post>) -> ImportAction<Post> {
        action
            .columns([
                ImportColumn::new(Post::title).required_mapping(),
                ImportColumn::new(Post::canonical_url).required_mapping(),
                ImportColumn::new(Post::excerpt),
                ImportColumn::relationship(Post::category_id, Category::name).fallback("News"),
            ])
            .resolve_record(Post::canonical_url)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DeleteAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add_export().add::<DeleteBulkAction>()
    }
}
