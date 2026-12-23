use serde::{Deserialize, Serialize};

use super::EntryBase;

/// An entry that lists the files whose paths its value holds, each with its name, type and size. The
/// value is a list of [`FileDetails`](crate::props::FileDetails). A file with a `viewer` opens over
/// the page, and any other downloads.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
}

builtin!(FileEntry);
