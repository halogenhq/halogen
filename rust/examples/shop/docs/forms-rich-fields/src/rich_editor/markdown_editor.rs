//! The samples of docs/forms/markdown-editor.md.

use halogen::form::*;

use crate::models::{Order, User};

pub mod usage {
    //#region forms/rich-editor/markdown-editor-1
    use halogen::form::{Form, MarkdownEditor};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([MarkdownEditor::new(Order::notes)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }
    }
    //#endregion forms/rich-editor/markdown-editor-1
}

pub fn toolbar_buttons(form: Form<Order>) -> Form<Order> {
    form.components([
        //#region forms/rich-editor/markdown-editor-toolbar
        MarkdownEditor::new(Order::notes).toolbar_buttons(&[
            &[
                MarkdownEditorTool::Bold,
                MarkdownEditorTool::Italic,
                MarkdownEditorTool::Link,
            ],
            &[
                MarkdownEditorTool::BulletList,
                MarkdownEditorTool::OrderedList,
            ],
        ]),
        //#endregion forms/rich-editor/markdown-editor-toolbar
    ])
}

pub fn without_toolbar_buttons(form: Form<Order>) -> Form<Order> {
    form.components([
        //#region forms/rich-editor/markdown-editor-3
        MarkdownEditor::new(Order::notes).without_toolbar_buttons(&[
            MarkdownEditorTool::Table,
            MarkdownEditorTool::CodeBlock,
        ]),
        //#endregion forms/rich-editor/markdown-editor-3
    ])
}

pub fn max_height(form: Form<Order>) -> Form<Order> {
    form.components([
        //#region forms/rich-editor/markdown-editor-4
        MarkdownEditor::new(Order::notes)
            .min_height("8rem")
            .max_height("24rem"),
        //#endregion forms/rich-editor/markdown-editor-4
    ])
}

pub fn max_length(form: Form<Order>) -> Form<Order> {
    form.components([
        //#region forms/rich-editor/markdown-editor-length
        MarkdownEditor::new(Order::notes).max_length(5_000),
        //#endregion forms/rich-editor/markdown-editor-length
    ])
}

pub fn images(form: Form<Order>) -> Form<Order> {
    form.components([
        //#region forms/rich-editor/markdown-editor-5
        MarkdownEditor::new(Order::notes).toolbar_buttons(&[
            &[MarkdownEditorTool::Bold, MarkdownEditorTool::Link],
            &[MarkdownEditorTool::AttachFiles],
        ]),
        //#endregion forms/rich-editor/markdown-editor-5
    ])
}

pub fn image_storage(form: Form<Order>) -> Form<Order> {
    form.components([
        //#region forms/rich-editor/markdown-editor-images
        MarkdownEditor::new(Order::notes)
            .toolbar_buttons(&[&[
                MarkdownEditorTool::Bold,
                MarkdownEditorTool::AttachFiles,
            ]])
            .file_attachments_disk("s3")
            .file_attachments_directory("orders/notes")
            .file_attachments_accepted_file_types(["image/jpeg", "image/png"])
            .file_attachments_max_size(8_192)
            .without_deleting_files_with_record(),
        //#endregion forms/rich-editor/markdown-editor-images
    ])
}

pub fn default(form: Form<Order>) -> Form<Order> {
    form.components([
        //#region forms/rich-editor/markdown-editor-6
        MarkdownEditor::new(Order::notes).default("**Gift wrap:** no"),
        //#endregion forms/rich-editor/markdown-editor-6
    ])
}

pub fn default_with(form: Form<Order>) -> Form<Order> {
    form.components([
        //#region forms/rich-editor/markdown-editor-7
        MarkdownEditor::new(Order::notes)
            .default_with(async |user: &User| Ok(format!("Taken by {}.", user.name))),
        //#endregion forms/rich-editor/markdown-editor-7
    ])
}
