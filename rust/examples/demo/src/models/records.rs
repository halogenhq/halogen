/// The words of the magazine's records that the staff read in their language: the kinds, levels and languages of
/// meetups, the headings that group the levels, where readers subscribed, and the line above the current publication. Its English messages are the catalog's fallback.
#[derive(Clone, Copy, halogen::i18n::Catalog)]
#[catalog(
    en = include_str!("../../resources/lang/records/en.json"),
    vi = include_str!("../../resources/lang/records/vi.json"),
)]
pub enum Records {
    #[key("meetups.kinds.talk")]
    Talk,
    #[key("meetups.kinds.workshop")]
    Workshop,
    #[key("meetups.kinds.social")]
    Social,
    #[key("meetups.levels.open")]
    OpenToAll,
    #[key("meetups.levels.beginner")]
    Beginner,
    #[key("meetups.levels.intermediate")]
    Intermediate,
    #[key("meetups.levels.advanced")]
    Advanced,
    #[key("meetups.levels.masterclass")]
    Masterclass,
    #[key("meetups.level_groups.hands_on")]
    HandsOn,
    #[key("meetups.level_groups.deep_dives")]
    DeepDives,
    #[key("meetups.languages.vi")]
    Vietnamese,
    #[key("meetups.languages.en")]
    English,
    #[key("meetups.languages.zh")]
    Chinese,
    #[key("meetups.languages.ja")]
    Japanese,
    #[key("meetups.languages.ko")]
    Korean,
    #[key("meetups.languages.fr")]
    French,
    #[key("subscribers.sources.website")]
    Website,
    #[key("subscribers.sources.panel")]
    Panel,
    #[key("subscribers.sources.import")]
    Import,
    #[key("publications.current")]
    CurrentPublication,
}
