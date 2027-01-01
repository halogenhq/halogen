use halogen::action::{Actions, EditAction};
use halogen::cluster::ClusterInfo;
use halogen::custom::CustomEntry;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, Operation, RichEditor, RichEditorTool, Section, TextInput};
use halogen::i18n::Label;
use halogen::schema::PageHeading;
use halogen::table::{Table, TextColumn};
use halogen::{Badge, Color, HasColor, HasOptions, Icon, Placement, RecordLessPage, ResourceConfiguration};

use crate::actions::{ResetText, SendTest};
use crate::email::subject_tags;
use crate::preview::{EmailTextsPreview, PreviewProps};
use crate::state::State;
use crate::texts::{LanguageText, Texts, needing_attention};
use crate::{EmailText, EmailTextsPolicy, EmailTextsUser};

/// An email's page: its path, its label and its place in the sidebar.
#[derive(Clone, Debug, Default)]
pub struct EmailPage {
    slug: &'static str,
    label: Option<Label>,
    placement: Placement,
}

impl EmailPage {
    pub(crate) fn of<E: EmailText>(placement: Placement) -> Self {
        Self {
            slug: E::NAME,
            label: Some(E::label()),
            placement,
        }
    }
}

impl ResourceConfiguration for EmailPage {
    fn slug(&self) -> Option<&str> {
        (!self.slug.is_empty()).then_some(self.slug)
    }

    fn navigation_label(&self) -> Option<Label> {
        self.label.clone()
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        ResourceConfiguration::cluster(&self.placement)
    }

    fn navigation_group(&self) -> Option<Label> {
        ResourceConfiguration::navigation_group(&self.placement)
    }
}

#[halogen::resource(
    store = Texts<E>,
    policy = EmailTextsPolicy,
    configuration = EmailPage,
    slug = "email-texts",
    model_label = "email text",
    plural_model_label = "email texts",
    navigation_label = "Email texts",
    record_title_attribute = LanguageText::language,
    navigation_icon = Icon::Mail,
    without_create_page
)]
impl<U: EmailTextsUser, E: EmailText> halogen::StoreHooks for EmailTextResource<U, E> {
    fn form(form: Form<LanguageText>) -> Form<LanguageText> {
        form.components((
            TextInput::new(LanguageText::subject)
                .label("Subject")
                .merge_tags(subject_tags::<E>())
                .required()
                .max_length(255)
                .column_span_full(),
            RichEditor::new(LanguageText::body)
                .label("Body")
                .merge_tags(E::Tag::options())
                .toolbar_buttons(&[
                    &[
                        RichEditorTool::Bold,
                        RichEditorTool::Italic,
                        RichEditorTool::Underline,
                        RichEditorTool::Link,
                    ][..],
                    &[RichEditorTool::H2, RichEditorTool::H3][..],
                    &[
                        RichEditorTool::BulletList,
                        RichEditorTool::OrderedList,
                        RichEditorTool::Blockquote,
                        RichEditorTool::HorizontalRule,
                    ][..],
                    &[RichEditorTool::MergeTags][..],
                    &[RichEditorTool::Undo, RichEditorTool::Redo][..],
                ])
                .required()
                .column_span_full(),
            EmailTextsPreview::computed("preview", PreviewProps::new(), |text: &LanguageText| {
                text.details.preview.clone()
            })
            .label("Preview")
            .column_span_full(),
            Section::new("Default text")
                .description("What goes out while this language has no text of yours.")
                .schema((
                    TextEntry::computed("default_subject", |text: &LanguageText| {
                        text.details.default_subject.clone()
                    })
                    .label("Subject"),
                    TextEntry::computed("default_body", |text: &LanguageText| text.details.default_body.clone())
                        .label("Body")
                        .html(),
                ))
                .columns(1)
                .collapsed()
                .column_span_full(),
        ))
    }

    fn table(table: Table<LanguageText>) -> Table<LanguageText> {
        table
            .columns((
                TextColumn::new(LanguageText::language).label("Language"),
                TextColumn::new(LanguageText::subject).label("Subject").wrap(),
                TextColumn::new(LanguageText::state)
                    .label("Text")
                    .badge()
                    .labels(State::options())
                    .colors(State::colors()),
                TextColumn::new(LanguageText::updated_at)
                    .label("Changed")
                    .since()
                    .placeholder("–"),
            ))
            .without_pagination()
    }

    fn infolist(infolist: Infolist<LanguageText>) -> Infolist<LanguageText> {
        infolist.components((
            TextEntry::new(LanguageText::state)
                .label("Text")
                .badge()
                .labels(State::options())
                .colors(State::colors()),
            TextEntry::new(LanguageText::updated_at)
                .label("Changed")
                .since()
                .placeholder("–"),
            EmailTextsPreview::computed("preview", PreviewProps::new(), |text: &LanguageText| {
                text.details.preview.clone()
            })
            .label("Preview")
            .column_span_full(),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<ResetText<U, E>>()
    }

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<EditAction>()
            .add::<SendTest<U, E>>()
            .add::<ResetText<U, E>>()
    }

    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<SendTest<U, E>>().add::<ResetText<U, E>>()
    }

    async fn navigation_badge(_user: &U) -> laravel::Result<Option<Badge>> {
        Ok(match needing_attention::<U, E>().await? {
            0 => None,
            count => Some(Badge::new(count).color(Color::Danger).tooltip("Texts that aren't sent")),
        })
    }

    async fn page_heading(_page: RecordLessPage, _user: &U) -> laravel::Result<PageHeading> {
        Ok(PageHeading {
            title: Some(E::label().text()),
            subheading: E::description().map(|description| description.text()),
            ..PageHeading::default()
        })
    }

    async fn record_heading(_operation: Operation, text: &LanguageText, _user: &U) -> laravel::Result<PageHeading> {
        Ok(PageHeading {
            subheading: text
                .details
                .notice
                .clone()
                .or_else(|| E::description().map(|description| description.text())),
            ..PageHeading::default()
        })
    }
}
