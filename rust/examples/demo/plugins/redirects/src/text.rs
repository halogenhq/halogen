/// The plugin's words, in English and in Vietnamese, which the panel that installs it registers. In a locale that it
/// doesn't ship, they read in English.
#[derive(Clone, Copy, halogen::i18n::Catalog)]
#[catalog(
    en = include_str!("../resources/lang/en.json"),
    vi = include_str!("../resources/lang/vi.json"),
)]
pub enum RedirectsText {
    #[key("redirects.model")]
    Model,
    #[key("redirects.plural")]
    Plural,
    #[key("redirects.navigation")]
    Navigation,
    #[key("redirects.old_link")]
    OldLink,
    #[key("redirects.leads_to")]
    LeadsTo,
    #[key("redirects.status")]
    Status,
    #[key("redirects.status_help")]
    StatusHelp,
    #[key("redirects.kept")]
    Kept,
    #[key("redirects.post")]
    Post,
    #[key("redirects.added_by_an_editor")]
    AddedByAnEditor,
    #[key("redirects.kept_by_editors")]
    KeptByEditors,
    #[key("redirects.old_link_taken")]
    OldLinkTaken,
    #[key("check.title")]
    CheckALink,
    #[key("check.link")]
    Link,
    #[key("check.link_help")]
    LinkHelp,
    #[key("check.answer")]
    Answer,
    #[key("check.answer_placeholder")]
    AnswerPlaceholder,
    #[key("check.post_links")]
    PostLinks,
    #[key("check.old_links_kept")]
    OldLinksKept,
    #[key("check.submit")]
    Check,
    #[key("check.leads_to")]
    LeadsToAnswer,
    #[key("check.served")]
    Served,
    #[key("notice.kept")]
    KeptLinks,
    #[key("notice.old_links_lead")]
    OldLinksLead,
    #[key("broken.lead")]
    BrokenLead,
    #[key("broken.download")]
    Download,
}
