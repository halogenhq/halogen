//! An export that a queue batch writes: a job for each [`CHUNK_SIZE`] records, then a callback that
//! puts the file together and notifies the user who asked for it.
//!
//! A `Queueable` can't be generic, so `#[halogen::resource]` generates the batch's job and callback
//! for each resource in the host crate, which keeps `halogen` free of a database driver. Each job
//! checks the panel's access rule and the policy's `export` ability again before it reads its records, and
//! keeps its rows on the export's files disk until the callback writes the file there. The file sits in a
//! directory of its user's own for the resource it came from, which only their download through that
//! resource reaches: the notification that links to it is theirs alone, and a user who may no longer
//! list the resource's records can't reach it through another resource's URL.

use laravel::auth::Authenticatable;
use laravel::storage::Disk;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::column::cell_text;
#[cfg(feature = "xlsx")]
use super::xlsx;
use super::{CHUNK_SIZE, ExportFormat, ExportRequest, Sheet, csv};
use crate::form::disk;
use crate::http::PanelUser;
use crate::schema::Status;
use crate::{Notification, NotificationAction, Panel};

/// The directory of a files disk that holds the users' exported files and the failed rows of their
/// imports, one directory for each user and resource.
pub(crate) const DIRECTORY: &str = "halogen-files";

/// A column of a queued export, as its jobs and its callback agree on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct QueuedColumn {
    pub(crate) name: String,
    pub(crate) label: String,
    pub(crate) is_protected: bool,
}

/// An export on its way through a queue batch, which its jobs and its callback carry:
/// `#[halogen::resource]` dispatches it through [`Resource::queue_export`](crate::Resource::queue_export).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueuedExport {
    id: String,
    resource: String,
    owner: String,
    request: ExportRequest,
    columns: Vec<QueuedColumn>,
    format: ExportFormat,
    rows: u64,
    /// The disk that holds the rows and the file, or the default disk.
    disk: Option<String>,
}

impl QueuedExport {
    pub(crate) fn new<U: Authenticatable>(
        resource: &str,
        user: &U,
        request: ExportRequest,
        columns: Vec<QueuedColumn>,
        format: ExportFormat,
        rows: u64,
        disk: Option<String>,
    ) -> Self {
        Self {
            id: laravel::str::ulid().to_string(),
            resource: resource.to_owned(),
            owner: owner(user),
            request,
            columns,
            format,
            rows,
            disk,
        }
    }

    /// What the user asked of the export: the list's query, whose search, filters, tab and sort
    /// select the records, and the selection's keys, if any.
    pub fn request(&self) -> &ExportRequest {
        &self.request
    }

    /// The columns of `sheet`, the columns that the user sees now, that the file has. Fails with a
    /// `403` when the sheet lacks one, as when their role changed since they asked for the export.
    pub fn sheet<M: 'static>(&self, sheet: Sheet<M>) -> laravel::Result<Sheet<M>> {
        let names: Vec<String> = self.columns.iter().map(|column| column.name.clone()).collect();
        sheet.select(Some(&names)).map_err(|_| changed_columns())
    }

    /// How many jobs write the rows: one for each [`CHUNK_SIZE`] records, and one for an empty list,
    /// whose file has its header alone.
    pub fn chunks(&self) -> u64 {
        self.rows.div_ceil(CHUNK_SIZE).max(1)
    }

    /// The offset and the number of the records that the job `chunk` writes, of those that the list
    /// matched when the export was queued.
    pub fn records_of(&self, chunk: u64) -> (u64, u64) {
        let offset = chunk * CHUNK_SIZE;
        (offset, CHUNK_SIZE.min(self.rows.saturating_sub(offset)))
    }

    /// The name of the batch, `halogen.export.{resource}`, which `halogen::testing` asserts on.
    pub fn batch_name(&self) -> String {
        format!("halogen.export.{}", self.resource)
    }

    /// Fails with a `403` when the panel's access rule no longer lets `user` in.
    pub async fn authorize<U: PanelUser>(&self, user: &U) -> laravel::Result<()> {
        let panel = laravel::resolve::<Panel<U>>().await?;
        panel.access.check(user).await?.authorize()
    }

    /// Keeps the rows of `models`, the records of the job `chunk`, until the callback writes the
    /// file. `record` gives each record's JSON with the values of its relation columns. Fails when
    /// `sheet`, the columns that the user sees now, isn't what they saw when they asked for the
    /// export, as when their role changed since: the file would mix two sets of columns.
    pub async fn write_chunk<M: 'static>(
        &self,
        chunk: u64,
        sheet: &Sheet<M>,
        models: &[M],
        record: impl Fn(&M) -> laravel::Result<Value>,
    ) -> laravel::Result<()> {
        if sheet.queued_columns() != self.columns {
            return Err(changed_columns());
        }
        let rows = models
            .iter()
            .map(|model| Ok(sheet.cells(model, &record(model)?)))
            .collect::<laravel::Result<Vec<_>>>()?;
        self.disk()?
            .put(&self.chunk_path(chunk), serde_json::to_vec(&rows)?)
            .await
    }

    /// Writes the file from the jobs' rows, deletes them, and returns the notification that links
    /// the user who asked for the export to the file.
    pub async fn finish<U: PanelUser>(&self) -> laravel::Result<Notification> {
        let panel = laravel::resolve::<Panel<U>>().await?;
        let disk = self.disk()?;
        let mut rows = Vec::new();
        for chunk in 0..self.chunks() {
            let chunk: Vec<Vec<Value>> = disk.json(&self.chunk_path(chunk)).await?;
            rows.extend(chunk);
        }
        let written = rows.len();
        let file = match self.format {
            ExportFormat::Csv => self.csv(rows).into_bytes(),
            #[cfg(feature = "xlsx")]
            ExportFormat::Xlsx => {
                let headers: Vec<String> = self.columns.iter().map(|column| column.label.clone()).collect();
                xlsx::workbook(&headers, rows)?
            }
        };
        let name = format!("{}.{}", self.id, self.format.extension());
        disk.put(&file_path(&self.owner, &self.resource, &name), file).await?;
        self.clean_up(&disk).await?;
        let url = panel.url(&format!("/{}/exports/{name}", self.resource));
        // A new tab, since the panel's own links are Inertia visits, which can't save a file.
        Ok(Notification::new(panel.trans("exports.completed.title", &[]))
            .body(panel.trans_choice("exports.completed.body", written))
            .status(Status::Success)
            .actions([NotificationAction::new(panel.trans("exports.completed.download", &[]))
                .url(url)
                .open_url_in_new_tab()
                .mark_as_read()]))
    }

    /// Deletes the rows that the jobs kept, and returns the notification that tells the user who
    /// asked for the export that it failed.
    pub async fn fail<U: PanelUser>(&self) -> laravel::Result<Notification> {
        let panel = laravel::resolve::<Panel<U>>().await?;
        self.clean_up(&self.disk()?).await?;
        Ok(Notification::new(panel.trans("exports.failed.title", &[]))
            .body(panel.trans("exports.failed.body", &[]))
            .status(Status::Danger))
    }

    /// The CSV file of `rows`, with its byte order mark and header, each cell protected unless its
    /// column opted out.
    fn csv(&self, rows: Vec<Vec<Value>>) -> String {
        let header = self
            .columns
            .iter()
            .map(|column| (column.label.as_str().into(), column.is_protected));
        let mut file = format!("{}{}", csv::BOM, csv::line(header));
        for row in rows {
            let cells = row.iter().zip(&self.columns);
            file.push_str(&csv::line(
                cells.map(|(cell, column)| (cell_text(cell).into(), column.is_protected)),
            ));
        }
        file
    }

    fn disk(&self) -> laravel::Result<Disk> {
        disk(self.disk.as_deref())
    }

    fn chunk_path(&self, chunk: u64) -> String {
        format!(
            "{}/{chunk:06}.json",
            work_directory(&self.owner, &self.resource, &self.id)
        )
    }

    async fn clean_up(&self, disk: &Disk) -> laravel::Result<()> {
        disk.delete_directory(&work_directory(&self.owner, &self.resource, &self.id))
            .await
    }
}

/// The error of a job whose user sees other columns than when they asked for the export.
fn changed_columns() -> laravel::Error {
    laravel::abort_with(403, "the columns that the user may see changed during the export")
}

/// The directory of `user`'s files: their key, as the session stores it, in hex, which keeps any key
/// one path segment.
pub(crate) fn owner<U: Authenticatable>(user: &U) -> String {
    hex(&serde_json::to_string(&user.auth_id()).unwrap_or_default())
}

/// The path of the file `name` that `owner` exported or imported through the resource `resource`, on
/// its files disk. The resource's own directory keeps a download through another resource's URL,
/// whose records the user may still list, from reaching it.
pub(crate) fn file_path(owner: &str, resource: &str, name: &str) -> String {
    format!("{DIRECTORY}/{owner}/{}/{name}", hex(resource))
}

/// The directory of the files disk where the jobs of `owner`'s export or import `id` through the
/// resource `resource` keep their rows until its callback writes the file.
pub(crate) fn work_directory(owner: &str, resource: &str, id: &str) -> String {
    file_path(owner, resource, id)
}

/// `text` in hex, which keeps any text one path segment.
fn hex(text: &str) -> String {
    text.bytes().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn export(rows: u64) -> QueuedExport {
        QueuedExport {
            id: "01J".into(),
            resource: "posts".into(),
            owner: "3432".into(),
            request: ExportRequest::default(),
            columns: vec![
                QueuedColumn {
                    name: "title".into(),
                    label: "Title".into(),
                    is_protected: true,
                },
                QueuedColumn {
                    name: "formula".into(),
                    label: "Formula".into(),
                    is_protected: false,
                },
            ],
            format: ExportFormat::Csv,
            rows,
            disk: None,
        }
    }

    #[test]
    fn the_jobs_split_the_rows_into_chunks() {
        assert_eq!(export(0).chunks(), 1);
        assert_eq!(export(0).records_of(0), (0, 0));
        assert_eq!(export(CHUNK_SIZE).chunks(), 1);
        let export = export(CHUNK_SIZE * 2 + 1);
        assert_eq!(export.chunks(), 3);
        assert_eq!(export.records_of(1), (CHUNK_SIZE, CHUNK_SIZE));
        assert_eq!(export.records_of(2), (CHUNK_SIZE * 2, 1));
        assert_eq!(export.batch_name(), "halogen.export.posts");
    }

    #[test]
    fn the_csv_file_protects_the_cells_of_every_column_that_did_not_opt_out() {
        let file = export(1).csv(vec![
            vec![Value::from("=1+1"), Value::from("=1+1")],
            vec![Value::from(5), Value::Null],
        ]);
        assert_eq!(file, "\u{feff}Title,Formula\r\n'=1+1,=1+1\r\n5,\r\n");
    }

    #[test]
    fn a_users_files_sit_in_a_directory_of_their_key() {
        #[derive(Clone)]
        struct User(String);
        impl Authenticatable for User {
            type Id = String;
            fn auth_id(&self) -> String {
                self.0.clone()
            }
            fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
                None
            }
            fn remember_token(&self) -> Option<&str> {
                None
            }
        }
        assert_eq!(owner(&User("a/b".into())), "22612f6222");
        assert_eq!(file_path("2a", "posts", "x.csv"), "halogen-files/2a/706f737473/x.csv");
        assert_ne!(
            file_path("2a", "posts", "x.csv"),
            file_path("2a", "subscribers", "x.csv"),
            "a file is reached through the resource it came from alone"
        );
    }
}
