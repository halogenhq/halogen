use halogen::PanelUser;
use laravel::auth::{Access, Authenticatable};
use laravel::hash::PasswordHash;
use laravel::lang;
use serde::{Deserialize, Serialize};

/// What the plugin asks of the application's user for its Documents page, as `impl DocumentsUser for User`. The page
/// lists every kept document of the tenant, whatever its record, so answer for the office's staff. A record's own
/// actions follow the document's [`authorize`](crate::Document::authorize).
pub trait DocumentsUser: PanelUser {
    /// Whether the user sees the Documents page and opens what it lists.
    fn can_view_documents(&self) -> bool;

    /// Whether the user emails a kept document from the page, and deletes one.
    fn can_manage_documents(&self) -> bool;
}

/// Who sees and changes the kept documents, as [`DocumentsUser`] answers.
pub struct DocumentsPolicy;

impl DocumentsPolicy {
    /// Opens the Documents page.
    pub fn view_any<U: DocumentsUser>(user: &U) -> Access {
        allow(user.can_view_documents(), "You can't see the documents.")
    }

    /// Opens a kept document.
    pub fn view<U: DocumentsUser, R>(user: &U, _document: &R) -> Access {
        Self::view_any(user)
    }

    /// A record's action makes a document, never the page.
    pub fn create<U: DocumentsUser>(_user: &U) -> bool {
        false
    }

    /// A kept document stays as it was made.
    pub fn update<U: DocumentsUser, R>(_user: &U, _document: &R) -> bool {
        false
    }

    /// Deletes a kept document with its file.
    pub fn delete<U: DocumentsUser, R>(user: &U, _document: &R) -> Access {
        Self::manage(user)
    }

    /// Emails a kept document.
    pub fn manage<U: DocumentsUser>(user: &U) -> Access {
        allow(user.can_manage_documents(), "You can't change the documents.")
    }
}

fn allow(allowed: bool, denial: &str) -> Access {
    if allowed {
        Access::allow()
    } else {
        Access::deny(lang::get!(denial))
    }
}

/// The user whom the plugin directory's check signs in, who sees and changes the documents.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CheckUser {
    pub id: i64,
}

impl Authenticatable for CheckUser {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl DocumentsUser for CheckUser {
    fn can_view_documents(&self) -> bool {
        true
    }

    fn can_manage_documents(&self) -> bool {
        true
    }
}
