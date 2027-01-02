use laravel::config::session::Driver;
use laravel::db::{self, Expr, col};
use laravel::http::Request;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use super::user_agent::UserAgent;
use super::{confirmation, impersonation};
use crate::PanelUser;
use crate::panel::{AnyPanel, user_type};
use crate::schema::props::{Device, DevicesState};

const SHOWN: u64 = 50;

pub(crate) async fn state<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    request: &Request,
) -> laravel::Result<Option<DevicesState>> {
    if !panel.auth.has_devices() || impersonation::is_impersonating(panel, request.session()?) {
        return Ok(None);
    }
    let logout_url = confirmation::password_of(panel, user).map(|_| panel.url("/devices"));
    let (items, more) = match list(panel, user, request).await? {
        Some((items, more)) => (Some(items), Some(more).filter(|more| *more > 0)),
        None => (None, None),
    };
    Ok((logout_url.is_some() || items.is_some()).then_some(DevicesState {
        items,
        logout_url,
        more,
    }))
}

// `None` where the panel can't tell the user's sessions.
async fn list<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    request: &Request,
) -> laravel::Result<Option<(Vec<Device>, u64)>> {
    let config = laravel::config();
    let settings = &config.session;
    if settings.driver != Driver::Database {
        return Ok(None);
    }
    let connection = match &settings.connection {
        Some(name) => db::connection(name)?,
        None => db::default_connection()?,
    };
    let sessions = connection.table(settings.table.as_str()).use_write_connection();
    let current = request.session()?.id();
    let of_user = col("user_id").eq(user_key(&serde_json::to_value(user.auth_id())?));

    // The table holds the keys of the session guard's users, which a request guard's user may have too. The panel's own
    // login page logs in the guard's users alone, and so does the application's, which leaves the key in this row.
    let has_own_login = panel.auth.login.is_some() && user_type::<U>().await.is_none();
    if !has_own_login {
        let own = sessions.clone().filter(of_user.clone() & col("id").eq(current.clone()));
        if !own.exists().await? {
            return Ok(None);
        }
    }

    let now = laravel::now().timestamp();
    let ended = now.checked_sub(*settings.lifetime).unwrap_or(Timestamp::MIN);
    let others = sessions.filter(of_user & col("id").ne(current) & col("last_activity").gt(ended));
    let rows: Vec<(Option<String>, Option<String>, Timestamp)> = others
        .clone()
        .select(["ip_address", "user_agent", "last_activity"])
        .latest("last_activity")
        .limit(SHOWN - 1)
        .get()
        .await?;
    let listed = rows.len() as u64;
    let more = if listed < SHOWN - 1 {
        0
    } else {
        others.count().await?.saturating_sub(listed)
    };

    let mut items = vec![Device {
        is_current: true,
        ..device(
            Some(request.ip().to_string()),
            request.header("user-agent").unwrap_or_default(),
            now,
        )
    }];
    items.extend(
        rows.into_iter()
            .map(|(ip, user_agent, last_activity)| device(ip, &user_agent.unwrap_or_default(), last_activity)),
    );
    Ok(Some((items, more)))
}

fn device(ip_address: Option<String>, user_agent: &str, last_active: Timestamp) -> Device {
    let UserAgent { browser, system, kind } = UserAgent::read(user_agent);
    Device {
        browser: browser.map(str::to_owned),
        ip_address,
        is_current: false,
        kind,
        last_active_at: last_active.strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
        system: system.map(str::to_owned),
    }
}

// In the column's type, which the framework picks by the key.
fn user_key(id: &Value) -> Expr {
    match id {
        Value::String(text) => match Uuid::parse_str(text) {
            Ok(uuid) => db::expr(uuid),
            Err(_) => db::expr(text.clone()),
        },
        id => match id.as_i64() {
            Some(number) => db::expr(number),
            None => db::expr(id.to_string()),
        },
    }
}
