/// What the plugin says, from `lang/en.json` and `lang/vi.json`, which the Go module's catalog matches key for key.
/// An application rewords the catalog, or gives it another locale, with the panel's
/// `catalog_translations::<PermissionsText>(locale, json)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::i18n::Catalog)]
#[catalog(en = include_str!("../lang/en.json"), vi = include_str!("../lang/vi.json"))]
pub enum PermissionsText {
    Role,
    Roles,
    Navigation,
    #[key("columns.name")]
    NameColumn,
    #[key("columns.abilities")]
    AbilitiesColumn,
    #[key("columns.users")]
    UsersColumn,
    #[key("columns.global")]
    GlobalColumn,
    #[key("form.name")]
    Name,
    #[key("form.abilities")]
    Abilities,
    #[key("form.abilities_hint")]
    AbilitiesHint,
    #[key("form.no_longer_checked")]
    NoLongerChecked,
    #[key("abilities.view_any")]
    ViewAny,
    #[key("abilities.view")]
    View,
    #[key("abilities.create")]
    Create,
    #[key("abilities.update")]
    Update,
    #[key("abilities.delete")]
    Delete,
    #[key("abilities.restore")]
    Restore,
    #[key("abilities.force_delete")]
    ForceDelete,
    #[key("abilities.export")]
    Export,
    #[key("abilities.import")]
    Import,
    #[key("abilities.reorder")]
    Reorder,
    #[key("abilities.share_views")]
    ShareViews,
    #[key("abilities.authorize_submit")]
    AuthorizeSubmit,
    #[key("assign.label")]
    Assign,
    #[key("assign.heading")]
    AssignHeading,
    #[key("assign.description")]
    AssignDescription,
    #[key("assign.give")]
    Give,
    #[key("assign.take")]
    Take,
    #[key("assign.saved")]
    Saved,
    #[key("users.column")]
    UsersRolesColumn,
    #[key("users.filter")]
    UsersRolesFilter,
    #[key("changes.roles")]
    RolesChange,
    #[key("denied.lacks_role")]
    LacksRole,
    #[key("denied.super_admin")]
    SuperAdminOnly,
    #[key("denied.rename_super_admin")]
    RenameSuperAdmin,
    #[key("denied.delete_super_admin")]
    DeleteSuperAdmin,
    #[key("denied.last_super_admin")]
    LastSuperAdmin,
    #[key("denied.global_role")]
    GlobalRole,
    #[key("denied.name_taken")]
    NameTaken,
    #[key("denied.unknown_role")]
    UnknownRole,
}

impl PermissionsText {
    /// The words of a method that most policies and pages declare, such as `update`.
    pub(crate) fn of_method(method: &str) -> Option<Self> {
        Some(match method {
            "view_any" => Self::ViewAny,
            "view" => Self::View,
            "create" => Self::Create,
            "update" => Self::Update,
            "delete" => Self::Delete,
            "restore" => Self::Restore,
            "force_delete" => Self::ForceDelete,
            "export" => Self::Export,
            "import" => Self::Import,
            "reorder" => Self::Reorder,
            "share_views" => Self::ShareViews,
            "authorize_submit" => Self::AuthorizeSubmit,
            _ => return None,
        })
    }
}
