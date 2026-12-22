use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use halogen::ai::{AccessTokenRow, PersonalAccessToken, TokenCredential};
use halogen::store::AccessTokenStore;
use laravel::model::model;
use laravel::time::Timestamp;

use super::User;
use super::tenants::PUBLISHER;

/// The personal access tokens, as a host's table keeps them: the user's key, the token, with its panel, and its hash.
static TOKENS: Mutex<Vec<(i64, PersonalAccessToken, String)>> = Mutex::new(Vec::new());
static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

#[model(table = "halogen_access_tokens")]
pub struct AccessTokens {
    id: i64,
}

impl AccessTokenStore<User> for AccessTokens {
    async fn create(user: &User, row: AccessTokenRow) -> laravel::Result<PersonalAccessToken> {
        let token = PersonalAccessToken {
            id: format!("{:026}", NEXT_TOKEN.fetch_add(1, Ordering::Relaxed)),
            panel: row.panel,
            name: row.name,
            grant: row.grant,
            last_used_at: None,
            expires_at: row.expires_at,
            revoked_at: None,
            created_at: laravel::now().timestamp(),
        };
        tokens().push((user.id, token.clone(), row.token_hash));
        Ok(token)
    }

    async fn tokens(user: &User, panel: &str) -> laravel::Result<Vec<PersonalAccessToken>> {
        Ok(tokens()
            .iter()
            .filter(|(owner, token, _)| *owner == user.id && token.panel == panel && token.revoked_at.is_none())
            .map(|(_, token, _)| token.clone())
            .collect())
    }

    async fn find(id: &str) -> laravel::Result<Option<TokenCredential<User>>> {
        Ok(tokens()
            .iter()
            .find(|(_, token, _)| token.id == id)
            .map(|(owner, token, hash)| TokenCredential {
                user: User {
                    id: *owner,
                    ..PUBLISHER
                },
                token: token.clone(),
                token_hash: hash.clone(),
            }))
    }

    async fn touch(_id: &str) -> laravel::Result<()> {
        Ok(())
    }

    async fn revoke(_user: &User, panel: &str, id: &str) -> laravel::Result<()> {
        for (_, token, _) in tokens()
            .iter_mut()
            .filter(|(_, token, _)| token.id == id && token.panel == panel)
        {
            token.revoked_at = Some(laravel::now().timestamp());
        }
        Ok(())
    }

    async fn prune(_before: Timestamp) -> laravel::Result<u64> {
        Ok(0)
    }

    async fn has_table() -> laravel::Result<bool> {
        Ok(true)
    }
}

fn tokens() -> MutexGuard<'static, Vec<(i64, PersonalAccessToken, String)>> {
    TOKENS.lock().unwrap_or_else(PoisonError::into_inner)
}
