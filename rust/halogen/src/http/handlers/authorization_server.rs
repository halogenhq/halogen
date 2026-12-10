//! The metadata of the panel's OAuth 2.1 authorization server (RFC 8414), at
//! `/.well-known/oauth-authorization-server{panel}`, whose issuer is the panel's URL.

use laravel::http::header;
use laravel::prelude::*;

use super::oauth_consents::server;
use crate::ai::oauth::authorization_server_metadata;
use crate::ai::oauth::enterprise::EnterpriseAuthorization;
use crate::http::PanelUser;
use crate::{Panel, PanelId};

/// The server's metadata, `GET /.well-known/oauth-authorization-server{panel}`: its endpoints under
/// the panel, the authorization code with `S256` PKCE, public clients known by their metadata
/// documents, the RFC 9207 `iss`, and with each turned on, dynamic registration and an identity
/// provider's grant.
pub(crate) async fn show<U: PanelUser, I: PanelId>(panel: Inject<Panel<U, I>>) -> laravel::Result<Response> {
    let (mcp, _) = server(&panel)?;
    let enterprise = laravel::config()
        .get::<EnterpriseAuthorization>()
        .is_some_and(EnterpriseAuthorization::is_enabled);
    let metadata = authorization_server_metadata(&panel.root_url(""), mcp, enterprise);
    Ok(([(header::CACHE_CONTROL, "public, max-age=3600")], Json(metadata)).into_response())
}
