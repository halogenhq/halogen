use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::ai::AiAccess;
use halogen::api::ApiAccess;
use halogen::form::prime::UnorderedList;
use halogen::form::{
    Builder, Callout, Date, DateTimePicker, FileUpload, FileVisibility, Form, FormState, MorphToSelect,
    MorphToSelectType, Operation, Radio, RichEditor, RichEditorTool, Select, Step, TextInput, Textarea, ToggleButtons,
    Wizard, field,
};
use halogen::i18n::Catalog;
use halogen::table::{Nulls, SortDirection, Table, TextColumn, UntranslatedFilter};
use halogen::{Color, HasOptions, Icon, Status};
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, Weekday};

use crate::admin::actions::{SendIssue, SendTestIssue};
use crate::admin::navigation::Desk;
use crate::admin::newsroom::Newsroom;
use crate::http::handlers::posts;
use crate::models::{
    HeadingBlock, Issue, IssuePolicy, IssueSection, IssueStatus, Meetup, Post, Publication, SponsorBlock, StoryBlock,
    SubscriberTag, User,
};

/// The time zone that the newsletter goes out in.
const SEND_ZONE: &str = "Asia/Ho_Chi_Minh";

/// When `meetup` starts, in the newsletter's time zone.
pub(in crate::admin) fn meetup_time(meetup: &Meetup) -> Option<String> {
    let zone = TimeZone::get(SEND_ZONE).ok()?;
    let starts = meetup.starts_at.to_zoned_datetime(zone);
    Some(starts.strftime("%A %-d %B %Y, %H:%M").to_string())
}

/// 08:00 on the Monday after today, in the newsletter's time zone.
fn next_monday_morning() -> Option<Timestamp> {
    let zone = TimeZone::get(SEND_ZONE).ok()?;
    let today = laravel::now().timestamp().to_zoned_datetime(zone.clone()).date();
    let monday = today.nth_weekday(1, Weekday::Monday).ok()?;
    Some(monday.at(8, 0, 0, 0).to_zoned_datetime(zone).ok()?.timestamp())
}

/// A story that is one of the magazine's posts starts from the post's title, its excerpt, and its
/// address: its page on the website once it's public, or else where a syndicated post first ran,
/// which the editor then rewrites for the newsletter. Only a post of the issue's own title fills it.
async fn fill_story(state: &mut FormState<StoryBlock>, _user: &User) -> laravel::Result<()> {
    let Some(post) = state.get(StoryBlock::post_id).flatten() else {
        return Ok(());
    };
    let Some(publication) = Publication::find(halogen::tenancy::key::<Publication>()?).await? else {
        return Ok(());
    };
    let post = Post::query()
        .filter(Post::id.eq(post))
        .filter(Post::publication_id.eq(publication.id))
        .first()
        .await?;
    if let Some(post) = post {
        let url = if post.is_public() {
            Some(posts::url(&publication, &post)?)
        } else {
            post.canonical_url.clone()
        };
        if let Some(url) = url {
            state.set(StoryBlock::url, url);
        }
        if let Some(excerpt) = post.excerpt {
            state.set(StoryBlock::summary, excerpt);
        }
        state.set(StoryBlock::title, post.title);
    }
    Ok(())
}

/// The newsletter's issues, which the editors compose step by step and plan together in each issue's
/// thread.
#[halogen::resource(
    model = Issue,
    policy = IssuePolicy,
    model_label = Newsroom::IssuesModel,
    plural_model_label = Newsroom::IssuesPlural,
    navigation_label = Newsroom::IssuesNavigation,
    tenant = Publication,
    tenant_ownership_relationship = Issue::publication_id,
    discussions,
    navigation_icon = Icon::Send,
    navigation_group = Desk::Audience,
    navigation_sort = 2,
    record_title_attribute = Issue::subject
)]
impl halogen::ResourceHooks for IssueResource {
    /// A campaign is built in three steps, each of which the server validates over Precognition
    /// before the next opens. An issue that exists has been through them, so its edit page opens
    /// any step at once.
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((Wizard::new()
            .skippable_on(Operation::Edit)
            .step(
                Step::new(Newsroom::IssuesCompose)
                    .description(Newsroom::IssuesComposeHelp)
                    .icon(Icon::PenLine)
                    .schema((
                        TextInput::new(Issue::number)
                            .label(Newsroom::IssuesNumber)
                            .required()
                            .min_value(1)
                            .unique()
                            .disabled_on(Operation::Edit),
                        TextInput::new(Issue::subject)
                            .label(Newsroom::IssuesSubject)
                            .required()
                            .max_length(150),
                        TextInput::new(Issue::preheader)
                            .label(Newsroom::IssuesPreheader)
                            .translatable()
                            .max_length(150)
                            .helper_text(Newsroom::IssuesPreheaderHelp),
                        // The week opens with an article, or with the meetup that comes up.
                        MorphToSelect::new(
                            Issue::lead_type,
                            Issue::lead_id,
                            (
                                MorphToSelectType::new(Post::title).label(Newsroom::IssuesPost),
                                MorphToSelectType::new(Meetup::title)
                                    .label(Newsroom::IssuesMeetup)
                                    .query_with(|meetups, _: &User| meetups.filter(Meetup::cancelled_at.is_null()))
                                    .option_description_with(meetup_time),
                            ),
                        )
                        .label(Newsroom::IssuesLead),
                        // The note greets each reader by name, which the send fills in. Email clients
                        // mangle tables, so its toolbar has none.
                        RichEditor::new(Issue::intro)
                            .label(Newsroom::IssuesEditorsNote)
                            .toolbar_buttons::<RichEditorTool>(&[
                                &[RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                                &[RichEditorTool::BulletList, RichEditorTool::OrderedList],
                                &[RichEditorTool::MergeTags],
                                &[RichEditorTool::Undo, RichEditorTool::Redo],
                            ])
                            .merge_tags([
                                (SubscriberTag::FirstName, Newsroom::SubscribersFirstName),
                                (SubscriberTag::Email, Newsroom::SubscribersEmail),
                            ]),
                    )),
            )
            .step(
                Step::new(Newsroom::IssuesSections)
                    .description(Newsroom::IssuesSectionsHelp)
                    .icon(Icon::LayoutList)
                    // An issue pays for itself with one sponsor at most. A late story goes in where it belongs,
                    // between the sections around it, and a written story is only deleted once confirmed.
                    .schema((Builder::new(Issue::sections)
                        .block(
                            IssueSection::heading
                                .label(Newsroom::IssuesHeading)
                                .icon(Icon::Heading2),
                            |heading| {
                                heading.components((TextInput::new(HeadingBlock::content)
                                    .label(Newsroom::IssuesHeading)
                                    .hidden_label()
                                    .required()
                                    .max_length(100),))
                            },
                        )
                        .block(
                            IssueSection::story.label(Newsroom::IssuesStory).icon(Icon::Newspaper),
                            |story| {
                                story.components((
                                    Select::relationship(StoryBlock::post_id, Post::title)
                                        .label(Newsroom::IssuesPost)
                                        .helper_text(Newsroom::IssuesPostHelp)
                                        .after_state_updated(fill_story),
                                    TextInput::new(StoryBlock::title)
                                        .label(Newsroom::IssuesStoryTitle)
                                        .required()
                                        .max_length(150),
                                    Textarea::new(StoryBlock::summary)
                                        .label(Newsroom::IssuesSummary)
                                        .required()
                                        .rows(3)
                                        .max_length(500),
                                    TextInput::new(StoryBlock::url)
                                        .label(Newsroom::IssuesUrl)
                                        .required()
                                        .url(),
                                ))
                            },
                        )
                        .block(
                            IssueSection::sponsor
                                .label(Newsroom::IssuesSponsor)
                                .icon(Icon::BadgeDollarSign)
                                .max_items(1),
                            |sponsor| {
                                sponsor.columns(2).components((
                                    TextInput::new(SponsorBlock::name)
                                        .label(Newsroom::IssuesSponsorName)
                                        .required()
                                        .max_length(100),
                                    TextInput::new(SponsorBlock::url)
                                        .label(Newsroom::IssuesUrl)
                                        .required()
                                        .url(),
                                    Textarea::new(SponsorBlock::blurb)
                                        .label(Newsroom::IssuesBlurb)
                                        .required()
                                        .max_length(300)
                                        .column_span_full(),
                                    FileUpload::new(SponsorBlock::logo)
                                        .label(Newsroom::IssuesLogo)
                                        .image()
                                        .disk("public")
                                        .directory("sponsors")
                                        .visibility(FileVisibility::Public)
                                        .max_size(1024),
                                ))
                            },
                        )
                        .block_icons()
                        .add_action_label(Newsroom::IssuesAddSection)
                        .add_between()
                        .requires_delete_confirmation()
                        .max_items(20)
                        .cloneable()
                        .collapsed(),)),
            )
            .step(
                Step::new(Newsroom::IssuesSchedule)
                    .description(Newsroom::IssuesScheduleHelp)
                    .icon(Icon::CalendarClock)
                    .schema((
                        Callout::new(Newsroom::IssuesHanoiTime)
                            .description(Newsroom::IssuesHanoiTimeHelp)
                            .status(Status::Warning),
                        // What the editor checks before scheduling, since a sent issue can't be taken back.
                        UnorderedList::new([
                            Newsroom::IssuesCheckTest,
                            Newsroom::IssuesCheckLinks,
                            Newsroom::IssuesCheckSponsor,
                        ]),
                        ToggleButtons::new(Issue::track_opens)
                            .boolean()
                            .label(Newsroom::IssuesTrackOpens)
                            .required()
                            .default(false),
                        // An issue is sent by the mailing, never by hand: the editor sees where the
                        // issue ends up, but can't choose it.
                        Radio::new(Issue::status)
                            .label(Newsroom::IssuesStatus)
                            .enum_options()
                            .disabled_options_with(|status| status == "sent")
                            .inline()
                            .required()
                            .default(IssueStatus::Draft),
                        // The newsletter goes out on Monday mornings.
                        DateTimePicker::new(Issue::send_at)
                            .label(Newsroom::IssuesSendAt)
                            .timezone(SEND_ZONE)
                            .default_with(|_: &User| next_monday_morning())
                            .after_date(Date::Now)
                            .visible_when(field(Issue::status).eq("scheduled"))
                            .required_when(field(Issue::status).eq("scheduled")),
                    )),
            ),))
    }

    /// The readers already have a sent issue, so its form no longer changes it.
    async fn form_locked(issue: &Issue, _user: &User) -> Option<String> {
        (issue.status == IssueStatus::Sent).then(|| Newsroom::IssuesLocked.message())
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table
            .columns((
                TextColumn::new(Issue::number)
                    .label(Newsroom::IssuesNumber)
                    .prefix("#")
                    .sortable(),
                TextColumn::new(Issue::subject)
                    .label(Newsroom::IssuesSubject)
                    .searchable()
                    .limit(60),
                TextColumn::new(Issue::preheader)
                    .label(Newsroom::IssuesPreheader)
                    .translatable()
                    .limit(60)
                    .placeholder(Newsroom::IssuesNoPreheader)
                    .toggleable_hidden_by_default(),
                TextColumn::new(Issue::status)
                    .label(Newsroom::IssuesStatus)
                    .badge()
                    .labels(IssueStatus::options())
                    .colors([
                        (IssueStatus::Scheduled, Color::Warning),
                        (IssueStatus::Sent, Color::Success),
                    ]),
                // The issues that no one has scheduled yet come first, either way. The send time
                // reads in the newsletter's zone, as the form sets it, wherever the editor is.
                TextColumn::new(Issue::send_at)
                    .label(Newsroom::IssuesSends)
                    .date_time()
                    .timezone(SEND_ZONE)
                    .sortable()
                    .sort_nulls(Nulls::First),
                TextColumn::new(Issue::sent_at)
                    .label(Newsroom::IssuesSent)
                    .date_time()
                    .sortable(),
            ))
            // What the desk translates before an issue is scheduled.
            .filters((UntranslatedFilter::new(Issue::preheader).label(Newsroom::IssuesPreheaderUntranslated),))
            .default_sort(Issue::number, SortDirection::Desc)
            .without_create_another()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<SendTestIssue>().add::<EditAction>().add::<DeleteAction>()
    }

    /// The editor reads the issue through on its View page, and sends it from there.
    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<SendTestIssue>().add::<SendIssue>().add::<EditAction>()
    }

    /// An editor has an AI client send the issue they approved and follows the send to the end.
    fn ai() -> AiAccess<Self> {
        AiAccess::read().action::<SendIssue>()
    }

    /// The newsletter's scheduler sends the week's issue at its time, and follows the send at its run.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read().action::<SendIssue>()
    }
}
