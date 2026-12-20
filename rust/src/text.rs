/// What the plugin says, from `lang/en.json`, which `ui` copies into both languages' packages.
/// An application rewords the catalog, or gives it another locale, with the panel's
/// `catalog_translations::<TagsText>(locale, json)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::i18n::Catalog)]
#[catalog(en = include_str!("../lang/en.json"), vi = include_str!("../lang/vi.json"))]
pub enum TagsText {
    Tag,
    Tags,
    TypeTag,
    TypeTags,
    #[key("columns.name")]
    NameColumn,
    #[key("columns.records")]
    RecordsColumn,
    #[key("field.remove")]
    Remove,
    #[key("field.create")]
    Create,
    #[key("field.empty")]
    Empty,
    #[key("field.unknown")]
    UnknownTag,
    #[key("field.unnamed")]
    UnnamedTag,
    #[key("field.existing")]
    ExistingTags,
    #[key("rename.label")]
    Rename,
    #[key("rename.heading")]
    RenameHeading,
    #[key("rename.description")]
    RenameDescription,
    #[key("rename.names")]
    Names,
    #[key("rename.language")]
    Language,
    #[key("rename.language_placeholder")]
    LanguagePlaceholder,
    #[key("rename.name")]
    Name,
    #[key("rename.not_a_language")]
    NotALanguage,
    #[key("rename.taken")]
    NameTaken,
    #[key("rename.renamed")]
    Renamed,
    #[key("denied.manage")]
    CantManage,
    #[key("denied.write")]
    CantWrite,
}
