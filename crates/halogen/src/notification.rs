use laravel::inertia;

use crate::schema::{self, Status};

/// A toast for the page that the response leads to, such as after a save that redirects:
///
/// ```ignore
/// Notification::new("Saved.").status(Status::Success).send()?;
/// Ok(Redirect::back())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Notification(schema::Notification);

impl Notification {
    /// A notification with the `Info` status until [`status`](Self::status) sets another.
    pub fn new(title: impl Into<String>) -> Self {
        Self(schema::Notification {
            title: title.into(),
            body: None,
            status: Status::Info,
        })
    }

    /// Text shown below the title.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.0.body = Some(body.into());
        self
    }

    pub fn status(mut self, status: Status) -> Self {
        self.0.status = status;
        self
    }

    /// Flashes the notification as the `toast` of the next page.
    pub fn send(self) -> laravel::Result<()> {
        inertia::flash("toast", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_toast_of_the_next_page() {
        let notification = Notification::new("Deleted 0.")
            .body("Nothing matched.")
            .status(Status::Danger);
        assert_eq!(
            notification.0,
            schema::Notification {
                title: "Deleted 0.".into(),
                body: Some("Nothing matched.".into()),
                status: Status::Danger,
            }
        );
        assert_eq!(Notification::new("Hi").0.status, Status::Info);
    }
}
