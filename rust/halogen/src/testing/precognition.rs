use laravel::testing::{TestRequest, TestResponse};

use crate::IntoModelColumns;
use crate::relation_manager::LINKED;

/// Precognition requests, which validate and authorize a write as the browser's modal steps and live
/// validation do, and stop before it: `reviews.link::<AssociateAction>([post.id]).precognitive()`.
pub trait MakesPrecognitiveRequests {
    /// Sends the request as a Precognition request, which answers `204` when the write would pass,
    /// or the `422` of its errors.
    fn precognitive(self) -> TestRequest;

    /// Sends the request as a Precognition request that validates the fields of `columns` alone, as
    /// a step of a modal does: `.precognitive_only([Post::title])`.
    fn precognitive_only<M>(self, columns: impl IntoModelColumns<M>) -> TestRequest;
}

impl MakesPrecognitiveRequests for TestRequest {
    fn precognitive(self) -> TestRequest {
        self.header("accept", "application/json").header("precognition", "true")
    }

    fn precognitive_only<M>(self, columns: impl IntoModelColumns<M>) -> TestRequest {
        self.precognitive()
            .header("precognition-validate-only", columns.into_names().join(","))
    }
}

/// The assertions on the answer to a [`MakesPrecognitiveRequests`] request.
pub trait AssertsPrecognition {
    /// Asserts that the Precognition request passed: a `204` with `precognition-success: true`.
    ///
    /// # Panics
    ///
    /// When the response isn't Precognition's, or the request failed.
    fn assert_precognition_valid(&self) -> &Self;

    /// Asserts that the Precognition request failed on the fields of `columns`, as a write's `422`
    /// names them, such as `[Post::title]`, or a tuple to mix their types.
    ///
    /// # Panics
    ///
    /// When the response isn't Precognition's, or a field of `columns` has no error.
    fn assert_precognition_invalid<M>(&self, columns: impl IntoModelColumns<M>) -> &Self;

    /// Asserts that the Precognition request of a relation manager's link, `AttachAction`'s or
    /// `AssociateAction`'s, failed on the records that it links.
    ///
    /// # Panics
    ///
    /// When the response isn't Precognition's, or its errors leave out the linked records.
    fn assert_precognition_link_invalid(&self) -> &Self;
}

impl AssertsPrecognition for TestResponse {
    #[track_caller]
    fn assert_precognition_valid(&self) -> &Self {
        self.assert_header("precognition", "true")
            .assert_no_content()
            .assert_header("precognition-success", "true")
    }

    #[track_caller]
    fn assert_precognition_invalid<M>(&self, columns: impl IntoModelColumns<M>) -> &Self {
        self.assert_header("precognition", "true")
            .assert_status(422)
            .assert_invalid(&columns.into_names())
    }

    #[track_caller]
    fn assert_precognition_link_invalid(&self) -> &Self {
        self.assert_header("precognition", "true")
            .assert_status(422)
            .assert_invalid(&[LINKED])
    }
}
