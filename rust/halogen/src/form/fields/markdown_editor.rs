use std::borrow::Cow;
use std::marker::PhantomData;

use serde_json::json;

use super::file_upload::{FileRules, FileStorage, FileVisibility, Upload};
use super::rich_editor::Content;
use crate::form::rules::text_rules;
use crate::form::{DefaultWith, Field, field, json_schema};
use crate::model_column::{ModelColumn, Text};
use crate::panel::css_length;
use crate::schema::{self, MarkdownEditorTool};

const DEFAULT_TOOLBAR: &[&[MarkdownEditorTool]] = {
    use MarkdownEditorTool::*;
    &[
        &[Bold, Italic, Strike, Link],
        &[Heading],
        &[Blockquote, CodeBlock, BulletList, OrderedList],
        &[Table],
        &[Undo, Redo],
    ]
};

const ACCEPTED_FILE_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];
const MAX_SIZE_KB: u32 = 12_288;

/// A Markdown editor for a text column: a textarea whose toolbar inserts Markdown, and a preview.
///
/// The column holds the Markdown as written, which may hold raw HTML: as in Filament, it is
/// sanitized when it is rendered, as the preview renders it, rather than when it is saved. Sanitize
/// it wherever you render it too.
///
/// While its toolbar holds [`MarkdownEditorTool::AttachFiles`], which the default toolbar leaves out,
/// the user attaches images, which upload as a [`FileUpload`](crate::form::FileUpload)'s files do and take its
/// tamper protection: the editor inserts each as `![name](token)`, and the save stores the file on the
/// public disk and writes its URL in the token's place. An image whose URL is on the attachments'
/// disk must be one that the record already holds, or the save is a `422`, and the images that the
/// text no longer holds are deleted once the save commits. Markdown keeps its images' URLs, so the
/// attachments' disk serves public URLs.
///
/// ```ignore
/// MarkdownEditor::new(Comment::body)
///     .toolbar_buttons(&[&[MarkdownEditorTool::Bold, MarkdownEditorTool::Link], &[MarkdownEditorTool::AttachFiles]])
///     .file_attachments_directory("comments")
///     .max_height("24rem")
/// ```
pub struct MarkdownEditor<M> {
    spec: MarkdownEditorSpec,
    model: PhantomData<fn() -> M>,
}

struct MarkdownEditorSpec {
    field: Field,
    toolbar_buttons: Vec<Vec<MarkdownEditorTool>>,
    attachments: Upload,
    min_height: Option<Cow<'static, str>>,
    max_height: Option<Cow<'static, str>>,
}

impl<M> std::fmt::Debug for MarkdownEditor<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("MarkdownEditor").finish_non_exhaustive()
    }
}

impl<M> MarkdownEditor<M> {
    /// A Markdown editor that writes `column`, labelled from the column's name unless `label` sets
    /// another, whose attachments are images of up to 12 MB on the `public` disk, at its root.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        let mut storage = FileStorage::default();
        storage.set_disk("public".to_owned());
        storage.set_visibility(FileVisibility::Public);
        let mut field = Field::of(&column, <C::Value as Text>::NULLABLE);
        field.rules_mut().text();
        field.set_json_schema(|| json_schema::schema(json!({ "type": "string", "contentMediaType": "text/markdown" })));
        if <C::Value as Text>::LOCALE_MAP {
            field.set_locale_map();
        }
        let mut editor = Self {
            spec: MarkdownEditorSpec {
                field,
                toolbar_buttons: DEFAULT_TOOLBAR.iter().map(|group| group.to_vec()).collect(),
                attachments: Upload {
                    storage,
                    directory: String::new(),
                    rules: FileRules {
                        image: true,
                        accepted_file_types: ACCEPTED_FILE_TYPES.map(String::from).into(),
                        max_size: Some(MAX_SIZE_KB),
                        ..FileRules::default()
                    },
                    content: Some(Content::markdown()),
                    ..Upload::default()
                },
                min_height: None,
                max_height: None,
            },
            model: PhantomData,
        };
        editor.spec.settle_attachments();
        editor
    }

    /// Sets the value the create page starts with, which a create also writes when the input leaves
    /// the field out. A required column needs one, unless the field is required on create.
    pub fn default(mut self, value: impl Into<String>) -> Self {
        self.spec.field.set_default(value.into().into());
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(async |user: &User| Ok(user.signature.clone()))`. A create also writes
    /// it when the input leaves the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens. An error of
    /// `default` answers the page.
    pub fn default_with<U, S>(
        mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = S> + Send + Sync + 'static,
    ) -> Self
    where
        U: Send + Sync + 'static,
        S: Into<String>,
    {
        self.spec
            .field
            .set_default_with(default, |value| Some(value.into().into()));
        self
    }

    /// Sets the toolbar's buttons, in groups, as in
    /// `toolbar_buttons(&[&[MarkdownEditorTool::Bold, MarkdownEditorTool::Italic], &[MarkdownEditorTool::Link]])`.
    pub fn toolbar_buttons(mut self, groups: &[&[MarkdownEditorTool]]) -> Self {
        self.spec.toolbar_buttons = groups.iter().map(|group| group.to_vec()).collect();
        self.spec.settle_attachments();
        self
    }

    /// Takes `tools` off the toolbar.
    pub fn without_toolbar_buttons(mut self, tools: &[MarkdownEditorTool]) -> Self {
        for group in &mut self.spec.toolbar_buttons {
            group.retain(|tool| !tools.contains(tool));
        }
        self.spec.toolbar_buttons.retain(|group| !group.is_empty());
        self.spec.settle_attachments();
        self
    }

    /// Stores the attached images on the disk named `disk`, as `config/filesystems` configures it,
    /// which serves them at public URLs: `public` unless set.
    pub fn file_attachments_disk(mut self, disk: impl Into<String>) -> Self {
        self.spec.attachments.storage.set_disk(disk.into());
        self.spec.settle_attachments();
        self
    }

    /// Stores the attached images in `directory` of the disk, such as `"comments"`.
    pub fn file_attachments_directory(mut self, directory: &str) -> Self {
        self.spec.attachments.directory = directory.trim_matches('/').to_owned();
        self.spec.settle_attachments();
        self
    }

    /// Takes only images of these MIME types, which the `mimes` rule checks by the file's content.
    pub fn file_attachments_accepted_file_types<S: Into<String>>(mut self, types: impl IntoIterator<Item = S>) -> Self {
        self.spec.attachments.rules.accepted_file_types = types.into_iter().map(Into::into).collect();
        self.spec.settle_attachments();
        self
    }

    /// Takes images of at most `kilobytes` kilobytes of 1,024 bytes. An upload request also stays
    /// under the server's upload limit, 16 MB unless `LimitUploads` raises it.
    pub fn file_attachments_max_size(mut self, kilobytes: u32) -> Self {
        self.spec.attachments.rules.max_size = Some(kilobytes);
        self.spec.settle_attachments();
        self
    }

    /// Keeps the attached images on their disk when their record is deleted for good, such as those of content that
    /// the application publishes elsewhere. Without it they go with the record, as
    /// [`FileUpload::without_deleting_files_with_record`](crate::form::FileUpload::without_deleting_files_with_record) tells.
    pub fn without_deleting_files_with_record(mut self) -> Self {
        self.spec.attachments.without_deleting_with_record = true;
        self.spec.settle_attachments();
        self
    }

    /// Sets the editor's least height, a CSS length such as `"16rem"`, which is `10rem` unless set.
    #[track_caller]
    pub fn min_height(mut self, height: impl Into<Cow<'static, str>>) -> Self {
        self.spec.min_height = Some(css_length(height.into()));
        self
    }

    /// Sets the editor's greatest height, a CSS length such as `"40rem"`, past which its text
    /// scrolls.
    #[track_caller]
    pub fn max_height(mut self, height: impl Into<Cow<'static, str>>) -> Self {
        self.spec.max_height = Some(css_length(height.into()));
        self
    }
}

impl MarkdownEditorSpec {
    fn attaches_files(&self) -> bool {
        self.toolbar_buttons
            .iter()
            .flatten()
            .any(|tool| *tool == MarkdownEditorTool::AttachFiles)
    }

    fn settle_attachments(&mut self) {
        if self.attaches_files() {
            self.field.set_upload(self.attachments.clone());
        } else {
            _ = self.field.take_upload();
        }
    }

    fn to_builtin(&self) -> schema::MarkdownEditor {
        let rules = self.field.field_rules();
        let attachments = self.field.upload().map(Upload::rules);
        schema::MarkdownEditor {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            max_length: rules.max_length_hint(),
            min_length: rules.min_length_hint(),
            toolbar_buttons: self.toolbar_buttons.clone(),
            file_attachments_accepted_file_types: attachments
                .map(|rules| rules.accepted_file_types.clone())
                .unwrap_or_default(),
            file_attachments_max_size: attachments.and_then(|rules| rules.max_size),
            min_height: self.min_height.as_deref().map(str::to_owned),
            max_height: self.max_height.as_deref().map(str::to_owned),
        }
    }
}

field!(MarkdownEditor, MarkdownEditorSpec);
text_rules!(MarkdownEditor);

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::form::FormComponentSpec;
    use crate::model_column::fixtures::Post;

    fn schema(field: MarkdownEditor<Post>) -> Value {
        serde_json::to_value(field.spec.to_schema()).unwrap()
    }

    #[test]
    fn an_editor_sends_its_toolbar_and_length_hints() {
        let body = schema(MarkdownEditor::new(Post::BODY).max_length(10_000));
        assert_eq!(body["component"], json!("MarkdownEditor"));
        assert_eq!(body["nullable"], json!(true));
        assert_eq!(body["maxLength"], json!(10_000));
        assert_eq!(body["toolbarButtons"][0], json!(["bold", "italic", "strike", "link"]));
        assert!(
            body.get("fileAttachmentsAcceptedFileTypes").is_none(),
            "the toolbar attaches nothing"
        );

        let title = schema(
            MarkdownEditor::new(Post::TITLE)
                .toolbar_buttons(&[&[MarkdownEditorTool::Bold], &[MarkdownEditorTool::Table]])
                .without_toolbar_buttons(&[MarkdownEditorTool::Table]),
        );
        assert!(title.get("nullable").is_none());
        assert_eq!(title["toolbarButtons"], json!([["bold"]]));
    }

    #[test]
    fn an_editor_attaches_images_while_its_toolbar_does() {
        let body = MarkdownEditor::new(Post::BODY)
            .toolbar_buttons(&[&[MarkdownEditorTool::Bold, MarkdownEditorTool::AttachFiles]])
            .file_attachments_directory("/comments/")
            .file_attachments_max_size(512)
            .min_height("12rem")
            .max_height("24rem");
        let upload = body.spec.field.upload().expect("the toolbar attaches files");
        assert!(upload.storage.is_public());
        assert_eq!(upload.directory, "comments");
        assert!(upload.content().is_some_and(Content::is_markdown));
        let described = schema(body);
        assert_eq!(
            described["fileAttachmentsAcceptedFileTypes"],
            json!(ACCEPTED_FILE_TYPES)
        );
        assert_eq!(described["fileAttachmentsMaxSize"], json!(512));
        assert_eq!(
            (&described["minHeight"], &described["maxHeight"]),
            (&json!("12rem"), &json!("24rem"))
        );

        let plain = MarkdownEditor::new(Post::BODY).without_toolbar_buttons(&[MarkdownEditorTool::AttachFiles]);
        assert!(plain.spec.field.upload().is_none(), "nothing uploads without the tool");
        assert!(schema(plain).get("fileAttachmentsAcceptedFileTypes").is_none());
    }

    #[test]
    fn markdown_is_written_as_it_is() {
        let body = MarkdownEditor::new(Post::BODY);
        let raw = json!("<script>x</script> **bold**");
        assert_eq!(
            body.spec.field.dehydrate_state(raw.clone()),
            raw,
            "it is sanitized when rendered"
        );
    }
}
