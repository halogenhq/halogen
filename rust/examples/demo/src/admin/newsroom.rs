/// The staff panel's own words where its Vietnamese staff read them beside Halogen's messages: the
/// desks of the sidebar with the links that the panel adds, the dashboard's filter, the details under
/// the global search's results, the posts' shelves, the comments' titles, the line above the current
/// title in the tenant menu and the queued tools' labels. Its English messages are the catalog's fallback.
#[derive(Clone, Copy, halogen::i18n::Catalog)]
#[catalog(
    en = include_str!("../../resources/lang/newsroom/en.json"),
    vi = include_str!("../../resources/lang/newsroom/vi.json"),
)]
pub enum Newsroom {
    #[key("desks.newsroom")]
    NewsroomDesk,
    #[key("desks.events")]
    EventsDesk,
    #[key("desks.audience")]
    AudienceDesk,
    #[key("desks.administration")]
    AdministrationDesk,
    #[key("desks.website")]
    Website,
    #[key("desks.operations")]
    Operations,
    #[key("desks.overview")]
    Overview,
    #[key("desks.new_post")]
    NewPost,
    #[key("desks.analytics")]
    Analytics,
    #[key("dashboard.days")]
    Days,
    #[key("search.author")]
    Author,
    #[key("search.category")]
    Category,
    #[key("search.uncategorized")]
    Uncategorized,
    #[key("search.venue")]
    Venue,
    #[key("search.online")]
    Online,
    #[key("search.date")]
    Date,
    #[key("search.meetup")]
    Meetup,
    #[key("posts.subheading")]
    PostsSubheading,
    #[key("posts.archived")]
    ArchivedPosts,
    #[key("posts.archived_subheading")]
    ArchivedPostsSubheading,
    #[key("comments.title")]
    CommentTitle,
    #[key("publications.current")]
    CurrentPublication,
    #[key("settings.rebuild_search_index")]
    RebuildSearchIndex,
    #[key("subscribers.remind_pending_readers")]
    RemindPendingReaders,
}
