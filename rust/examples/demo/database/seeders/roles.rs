use halogen_permissions::spatie_permission::{Identifier, Registrar, TeamRole};
use laravel::db::seeder;

use super::staff::member;
use crate::admin::permissions;
use crate::models::{Role, User};

/// Each member's persona role in both titles, and the editor-in-chief's, which Linh Tran holds. She took the activity
/// log from the viewers' role: the board reads the magazine, not who changed what in it.
#[seeder]
pub async fn roles() -> laravel::Result<()> {
    super::publications().await?;

    for member in User::query().get().await? {
        permissions::follow(&member, None).await?;
    }
    permissions::appoint_editor_in_chief(&member("test@example.com").await?).await?;

    let roles = permissions::persona_roles().await?;
    let Some((_, viewers)) = roles.iter().find(|(persona, _)| *persona == Role::Viewer) else {
        return Ok(());
    };
    let registrar = laravel::resolve::<Registrar<TeamRole>>().await?;
    let assignments = registrar.role(viewers).await?;
    Box::pin(assignments.revoke_permission_to(Identifier::Name("AdminPolicy::view_activity".to_owned()))).await
}
