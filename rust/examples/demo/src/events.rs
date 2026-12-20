use laravel::event::Event;

/// A reader posted a comment on the website, which waits for a moderator in the title's queue, whose list follows the
/// title's channel. It carries the comment's ID alone, since every member of the title's staff may hear it.
#[derive(Event)]
#[event(broadcast(private = "comments.{publication}"))]
pub struct CommentPosted {
    /// The title's slug, by which the panel's URLs and its channels name it.
    pub(crate) publication: String,
    pub comment: i64,
}

/// An issue on its way to the readers reached another percent of them, which the Issues list and the issue's page show
/// as it goes.
#[derive(Event)]
#[event(broadcast(private = "issues.{publication}"))]
pub struct IssueReachedReaders {
    /// The title's slug, by which the panel's URLs and its channels name it.
    pub(crate) publication: String,
    pub issue: i64,
}
