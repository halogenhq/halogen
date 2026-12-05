//! The `tracing` spans of a resource request's stages, which the code that
//! [`#[halogen::resource]`](crate::resource) generates opens around its policy checks, its
//! validation, its writes and its queries.

use std::future::IntoFuture;

use tracing::Instrument;
use tracing::instrument::Instrumented;

/// The stages of one resource request, `action` on the resource `resource`, each in its own span:
/// `halogen.authorize`, `halogen.validate`, `halogen.write` and `halogen.query`. Each span has the
/// attributes `halogen.resource`, the resource's slug, and `halogen.action`, such as `store` or the
/// name of a record action, and never a record's values, so that a trace tells which resource and
/// which action took the time without carrying what the records hold.
#[derive(Clone, Copy, Debug)]
pub struct Trace<'a> {
    resource: &'a str,
    action: &'a str,
}

impl<'a> Trace<'a> {
    /// The stages of `action` on the resource whose slug is `resource`.
    pub fn new(resource: &'a str, action: &'a str) -> Self {
        Self { resource, action }
    }

    /// `future`, a policy check, in a `halogen.authorize` span.
    pub fn authorize<F: IntoFuture>(self, future: F) -> Instrumented<F::IntoFuture> {
        let span = tracing::info_span!(
            "halogen.authorize",
            halogen.resource = self.resource,
            halogen.action = self.action
        );
        future.into_future().instrument(span)
    }

    /// `future`, the validation of the input, in a `halogen.validate` span.
    pub fn validate<F: IntoFuture>(self, future: F) -> Instrumented<F::IntoFuture> {
        let span = tracing::info_span!(
            "halogen.validate",
            halogen.resource = self.resource,
            halogen.action = self.action
        );
        future.into_future().instrument(span)
    }

    /// `future`, a write to the database, in a `halogen.write` span.
    pub fn write<F: IntoFuture>(self, future: F) -> Instrumented<F::IntoFuture> {
        let span = tracing::info_span!(
            "halogen.write",
            halogen.resource = self.resource,
            halogen.action = self.action
        );
        future.into_future().instrument(span)
    }

    /// `future`, a read of the records, in a `halogen.query` span.
    pub fn query<F: IntoFuture>(self, future: F) -> Instrumented<F::IntoFuture> {
        let span = tracing::info_span!(
            "halogen.query",
            halogen.resource = self.resource,
            halogen.action = self.action
        );
        future.into_future().instrument(span)
    }
}
