/// The portal's own words, beside Halogen's messages: the portal speaks Vietnamese, and its English
/// messages are the catalog's fallback.
#[derive(Clone, Copy, halogen::i18n::Catalog)]
#[catalog(
    en = include_str!("../../resources/lang/portal/en.json"),
    vi = include_str!("../../resources/lang/portal/vi.json"),
)]
pub enum Portal {
    #[key("sign_up.heading")]
    SignUpHeading,
    #[key("sign_up.notice")]
    SignUpNotice,
    #[key("sign_up.byline")]
    SignUpByline,
    #[key("drafts.post")]
    Post,
    #[key("drafts.posts")]
    Posts,
    #[key("drafts.my_posts")]
    MyPosts,
    #[key("drafts.title")]
    Title,
    #[key("drafts.stage")]
    Stage,
    #[key("drafts.excerpt")]
    Excerpt,
    #[key("drafts.content")]
    Content,
    #[key("drafts.updated")]
    Updated,
    #[key("drafts.submit_for_review")]
    SubmitForReview,
    #[key("drafts.too_many")]
    TooManyDrafts,
    #[key("drafts.slug_taken")]
    SlugTaken,
    #[key("calendar.title")]
    MeetupCalendar,
    #[key("calendar.meetups")]
    Meetups,
    #[key("calendar.this_week")]
    MeetupsThisWeek,
}
