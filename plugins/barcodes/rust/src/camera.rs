use halogen::i18n::Label;
use serde::Serialize;

use crate::Barcodes;

/// The words of the camera, in the reader's language.
#[derive(Serialize)]
pub(crate) struct CameraLabels {
    #[serde(rename = "use")]
    open: Label,
    hint: Label,
    light: Label,
    stop: Label,
    refused: Label,
    missing: Label,
    busy: Label,
    failed: Label,
}

impl CameraLabels {
    /// None where the request's panel has no [`camera`](Barcodes::camera).
    pub(crate) fn of_the_panel() -> Option<Self> {
        halogen::plugin_now::<Barcodes>()?.has_camera().then(|| Self {
            open: "Use the camera".into(),
            hint: "Hold the code in front of the camera.".into(),
            light: "Flashlight".into(),
            stop: "Stop the camera".into(),
            refused: "The browser lets this page use no camera. Allow it in the page's settings, or type the code."
                .into(),
            missing: "This device has no camera. Type the code.".into(),
            busy: "Another application uses the camera. Close it, or type the code.".into(),
            failed: "The camera can't read codes now. Type the code.".into(),
        })
    }
}
