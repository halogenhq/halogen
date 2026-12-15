// As Laravel's `Timebox`, which laravel-rust doesn't have (U15): the time of a guest's request tells nothing of the
// account (D38).

use std::time::Duration;

use tokio::time::{Instant, sleep_until};

// Above the slowest path that a guest without the password takes, one bcrypt check at laravel-rust's default cost of 12
// with the user's queries.
pub(crate) const DEFAULT_BUDGET: Duration = Duration::from_millis(500);

#[derive(Debug)]
pub(crate) struct Timebox {
    started: Instant,
    budget: Duration,
}

impl Timebox {
    pub(crate) fn start(budget: Duration) -> Self {
        Self {
            started: Instant::now(),
            budget,
        }
    }

    // Whatever the request found, so that its time tells nothing.
    pub(crate) async fn wait(self) {
        let elapsed = self.started.elapsed();
        if elapsed >= self.budget {
            tracing::warn!(
                budget_ms = self.budget.as_millis(),
                elapsed_ms = elapsed.as_millis(),
                "Panel request overran its timebox"
            );
            return;
        }
        sleep_until(self.started + self.budget).await;
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;
    use std::sync::{Arc, Mutex};

    use tokio::time::advance;
    use tracing::field::{Field, Visit};
    use tracing::{Event, Subscriber};
    use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

    use super::*;

    const BUDGET: Duration = Duration::from_millis(500);

    #[derive(Clone, Default)]
    struct Warnings(Arc<Mutex<Vec<String>>>);

    impl<S: Subscriber> Layer<S> for Warnings {
        fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
            if *event.metadata().level() == tracing::Level::WARN {
                let mut message = Message::default();
                event.record(&mut message);
                self.0.lock().unwrap().push(message.0);
            }
        }
    }

    #[derive(Default)]
    struct Message(String);

    impl Visit for Message {
        fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
            if !self.0.is_empty() {
                self.0.push(' ');
            }
            self.0.push_str(&format!("{}={value:?}", field.name()));
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_quick_request_waits_for_the_budget() {
        let started = Instant::now();
        let timebox = Timebox::start(BUDGET);
        advance(Duration::from_millis(20)).await;
        timebox.wait().await;
        assert_eq!(started.elapsed(), BUDGET);
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_request_waits_as_long_as_a_successful_one() {
        let run = async |fails: bool| {
            let started = Instant::now();
            let timebox = Timebox::start(BUDGET);
            let answer: Result<(), &str> = if fails { Err("wrong password") } else { Ok(()) };
            timebox.wait().await;
            (answer, started.elapsed())
        };
        assert_eq!(run(true).await, (Err("wrong password"), BUDGET));
        assert_eq!(run(false).await, (Ok(()), BUDGET));
    }

    #[tokio::test(start_paused = true)]
    async fn a_request_over_the_budget_answers_at_once_with_a_warning() {
        let warnings = Warnings::default();
        let _guard = tracing::subscriber::set_default(tracing_subscriber::registry().with(warnings.clone()));
        let timebox = Timebox::start(BUDGET);
        advance(Duration::from_millis(700)).await;
        let overran = Instant::now();
        timebox.wait().await;
        assert_eq!(overran.elapsed(), Duration::ZERO);
        let warnings = warnings.0.lock().unwrap();
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        for part in ["Panel request overran its timebox", "budget_ms=500", "elapsed_ms=700"] {
            assert!(warnings[0].contains(part), "{warnings:?}");
        }
    }
}
