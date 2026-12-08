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
}
