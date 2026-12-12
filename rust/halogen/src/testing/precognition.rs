use laravel::testing::{TestRequest, TestResponse};

use crate::IntoModelColumns;

/// Precognition requests, which validate and authorize a write as the browser's modal steps and live
/// validation do, and stop before it: `reviews.link::<AssociateAction>([post.id]).precognitive()`.
pub trait PrecognitiveRequests {
    /// Sends the request as a Precognition request, which answers `204` when the write would pass,
    /// or the `422` of its errors.
    fn precognitive(self) -> TestRequest;

    /// Sends the request as a Precognition request that validates the fields of `columns` alone, as
    /// a step of a modal does: `.precognitive_only([Post::title])`.
    fn precognitive_only<M>(self, columns: impl IntoModelColumns<M>) -> TestRequest;
}

impl PrecognitiveRequests for TestRequest {
    fn precognitive(self) -> TestRequest {
        self.header("accept", "application/json").header("precognition", "true")
    }

    fn precognitive_only<M>(self, columns: impl IntoModelColumns<M>) -> TestRequest {
        self.precognitive()
            .header("precognition-validate-only", columns.into_names().join(","))
    }
}

/// The assertions on the answer to a [`PrecognitiveRequests`] request.
pub trait AssertsPrecognition {
    /// Asserts that the Precognition request passed: a `204` with `precognition-success: true`.
    ///
    /// # Panics
    ///
    /// When the response isn't Precognition's, or the request failed.
    fn assert_precognition_valid(&self) -> &Self;

    /// Asserts that the Precognition request failed on `fields` alone, as a write's `422` names them,
    /// such as `["title"]` or a link's `["records"]`.
    ///
    /// # Panics
    ///
    /// When the response isn't Precognition's, or its errors name other fields.
    fn assert_precognition_invalid(&self, fields: &[&str]) -> &Self;
}

impl AssertsPrecognition for TestResponse {
    #[track_caller]
    fn assert_precognition_valid(&self) -> &Self {
        self.assert_header("precognition", "true")
            .assert_no_content()
            .assert_header("precognition-success", "true")
    }

    #[track_caller]
    fn assert_precognition_invalid(&self, fields: &[&str]) -> &Self {
        self.assert_header("precognition", "true")
            .assert_status(422)
            .assert_invalid(fields)
    }
}
