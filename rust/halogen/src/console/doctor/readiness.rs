use std::time::Duration;

use laravel::prelude::*;
use laravel::time::{ToSpan, ZonedDateTime};
use tokio::sync::Mutex;

use super::{Depth, checkup};
use crate::panel::AnyPanel;
use crate::{Panel, PanelId, PanelUser};

const TIMEOUT: Duration = Duration::from_secs(30);

/// What the server's last check told. A check inspects every resource's table and writes a file, so
/// the server keeps its result for ten seconds.
#[derive(Default)]
pub(crate) struct Readiness(Mutex<Option<Checked>>);

struct Checked {
    is_ready: bool,
    until: ZonedDateTime,
    /// What the log was last told keeps the server from being ready.
    told: Vec<String>,
}

impl Readiness {
    async fn is_ready<U: PanelUser>(&self, panel: &AnyPanel<U>) -> laravel::Result<bool> {
        // Held through the check, so that the requests that come meanwhile share it.
        let mut last = self.0.lock().await;
        if let Some(checked) = &*last
            && laravel::now() < checked.until
        {
            return Ok(checked.is_ready);
        }
        let mut told = last.take().map(|checked| checked.told).unwrap_or_default();
        let is_ready = match tokio::time::timeout(TIMEOUT, checkup(panel, Depth::Readiness)).await {
            Ok(Ok(report)) => {
                let blockers = report.blockers();
                if !blockers.is_empty() && blockers != told {
                    tracing::warn!("The {} panel isn't ready: {}", panel.id.id, blockers.join(" "));
                }
                told = blockers;
                told.is_empty()
            }
            Ok(Err(error)) => {
                laravel::report(error);
                false
            }
            Err(elapsed) => {
                laravel::report(elapsed);
                false
            }
        };
        *last = Some(Checked {
            is_ready,
            until: laravel::now().checked_add(10.seconds())?,
            told,
        });
        Ok(is_ready)
    }
}

/// `GET {panel}/ready`, which [`Panel::readiness_route`] adds: `503` when the panel's checks find a
/// [`Finding::Blocker`](super::Finding::Blocker) or can't run, and `204` otherwise.
pub(crate) async fn ready<U: PanelUser, I: PanelId>(panel: Inject<Panel<U, I>>) -> laravel::Result<StatusCode> {
    let is_ready = match &panel.http.readiness {
        Some(readiness) => readiness.is_ready(&panel).await?,
        None => false,
    };
    Ok(if is_ready {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    })
}
