use std::collections::BTreeMap;

use laravel::http::{Request, Response};
use laravel::session::Session;
use serde::{Deserialize, Serialize};
use serde_json::Value;

// The renderer sends its tab's name with each visit, and the browser again with the page that a redirect leads to.
const TAB: &str = "x-halogen-tab";

// The tab whose write flashed what the session holds.
const FLASHED_BY: &str = "halogen.flashed_by";

const WAITING: &str = "halogen.waiting_answers";

const SECONDS: i64 = 60;

// Where Inertia keeps the flash data and the errors, and where a validation flashes its own.
const ERRORS: &str = "errors";
const ANSWER: [&str; 3] = ["inertia.flash_data", "inertia.errors", ERRORS];

// What a write answered a tab whose page another tab's request came before.
#[derive(Serialize, Deserialize)]
struct Answer {
    until: i64,
    flashed: BTreeMap<String, Value>,
}

// Puts the answer to another tab aside, and brings back the one that waits for the request's own, which it names.
pub(super) fn take(request: &Request, session: &Session) -> Option<String> {
    let tab = request.header(TAB).map(str::to_owned);
    let now = laravel::now().timestamp().as_second();
    let mut waiting: BTreeMap<String, Answer> = session.pull(WAITING).unwrap_or_default();
    waiting.retain(|_, answer| answer.until > now);
    if let Some(other) = session.pull::<String>(FLASHED_BY).filter(|by| Some(by) != tab.as_ref()) {
        let flashed: BTreeMap<String, Value> = ANSWER
            .into_iter()
            .filter_map(|key| Some((key.to_owned(), session.pull(key)?)))
            .collect();
        if !flashed.is_empty() {
            let until = now + SECONDS;
            waiting.insert(other, Answer { until, flashed });
        }
    }
    if let Some(answer) = tab.as_ref().and_then(|tab| waiting.remove(tab)) {
        for (key, value) in answer.flashed {
            // Inertia drops its own once a page shows them, and the session drops a validation's after the request.
            if key == ERRORS {
                session.now(&key, value);
            } else {
                session.put(&key, value);
            }
        }
    }
    if !waiting.is_empty() {
        session.put(WAITING, waiting);
    }
    tab
}

// Another user has the session.
pub(crate) fn forget(session: &Session) {
    session.forget(WAITING);
    if session.pull::<String>(FLASHED_BY).is_some() {
        for key in ANSWER {
            session.forget(key);
        }
    }
}

// A browser that loads the next page whole names no tab, so what waits there is for whoever asks next.
pub(super) fn leave(tab: Option<String>, session: &Session, response: &Response) {
    if let Some(tab) = tab.filter(|_| !response.headers().contains_key("x-inertia-location")) {
        session.put(FLASHED_BY, tab);
    }
}
