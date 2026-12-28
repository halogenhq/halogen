use laravel::testing::{TestRequest, TestResponse};

use crate::IntoModelColumns;
use crate::resource::engine::managers::LINKED;

/// Precognition requests for some of a form's fields. [`TestRequest::precognitive`] sends one for all
/// of them.
pub trait MakesPrecognitiveRequests: super::sealed::Sealed {
    /// Sends the request as a Precognition request that validates the fields of `columns` alone, as
    /// a step of a modal does: `.precognitive_only([Post::title])`.
    fn precognitive_only<M>(self, columns: impl IntoModelColumns<M>) -> TestRequest;
}

impl MakesPrecognitiveRequests for TestRequest {
    fn precognitive_only<M>(self, columns: impl IntoModelColumns<M>) -> TestRequest {
        self.precognitive()
            .header("precognition-validate-only", columns.into_names().join(","))
    }
}

/// The assertions on a Precognition request that failed.
/// [`TestResponse::assert_successful_precognition`] is for one that passed.
pub trait AssertsPrecognition: super::sealed::Sealed {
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
