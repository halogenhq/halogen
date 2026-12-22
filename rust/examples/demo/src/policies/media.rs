use laravel::auth::{Access, policy};
use laravel::lang;

use crate::models::{Role, User};
use crate::stores::MediaFile;

/// The Media library, where the editors keep the images of the articles: they rename an image for what
/// it shows and delete the ones that no article shows any more, and the board browses them. Writers
/// attach images to their own articles and moderators keep the comments, so neither opens the library.
/// Its abilities' names, such as `ImagePolicy::delete`, stay apart from the Media library plugin's
/// `MediaPolicy`, which decides the meetups' photos.
pub struct ImagePolicy;

#[policy]
impl ImagePolicy {
    pub fn view_any(user: &User) -> Access {
        if user.role.can_edit() || user.role == Role::Viewer {
            Access::allow()
        } else {
            Access::deny(lang::get!("The editors keep the articles' images."))
        }
    }

    /// Images arrive through the rich editor of the article that shows them.
    pub fn create(_user: &User) -> Access {
        Access::deny(lang::get!("Attach an image to an article from its editor."))
    }

    pub fn update(user: &User, _image: &MediaFile) -> Access {
        keeps(user)
    }

    /// An image that an article shows stays, so that no article loses a picture.
    pub async fn delete(user: &User, image: &MediaFile) -> laravel::Result<Access> {
        if !user.role.can_edit() {
            return Ok(keeps(user));
        }
        Ok(if image.is_shown().await? {
            Access::deny(lang::get!(
                "An article shows this image: take it out of the article first."
            ))
        } else {
            Access::allow()
        })
    }
}

fn keeps(user: &User) -> Access {
    if user.role.can_edit() {
        Access::allow()
    } else {
        Access::deny(lang::get!("The editors keep the articles' images."))
    }
}
