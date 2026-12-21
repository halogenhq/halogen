//! The samples of docs/forms/rich-editor.md.

pub mod usage {
    //#region forms/rich-editor/markdown-editor-1
    use halogen::form::{
        DateTimePicker, Form, MarkdownEditor, MarkdownEditorTool, Select, TextInput,
    };
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            use MarkdownEditorTool::*;

            form.components((
                TextInput::new(Order::number)
                    .required()
                    .max_length(20)
                    .unique(),
                Select::relationship(Order::customer_id, Customer::name).required(),
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
                // What the customer asked for, and what went out instead.
                MarkdownEditor::new(Order::notes)
                    .toolbar_buttons(&[&[Bold, Italic, Link], &[BulletList, OrderedList]])
                    .max_length(5_000)
                    .column_span_full(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/rich-editor/markdown-editor-1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod without_toolbar_buttons {
    use crate::models::Order;
    use halogen::form::*;
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/rich-editor/markdown-editor-3
            MarkdownEditor::new(Order::notes).without_toolbar_buttons(&[
                MarkdownEditorTool::Table,
                MarkdownEditorTool::CodeBlock,
            ]),
            //#endregion forms/rich-editor/markdown-editor-3
        ))
    }
}

pub mod max_height {
    use crate::models::Order;
    use halogen::form::*;
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/rich-editor/markdown-editor-4
            MarkdownEditor::new(Order::notes)
                .min_height("8rem")
                .max_height("24rem"),
            //#endregion forms/rich-editor/markdown-editor-4
        ))
    }
}

pub mod images {
    use crate::models::Order;
    use halogen::form::*;
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/rich-editor/markdown-editor-5
            MarkdownEditor::new(Order::notes)
                .toolbar_buttons(&[
                    &[MarkdownEditorTool::Bold, MarkdownEditorTool::Link],
                    &[MarkdownEditorTool::AttachFiles],
                ])
                .file_attachments_directory("orders/notes")
                .file_attachments_accepted_file_types(["image/jpeg", "image/png"])
                .file_attachments_max_size(8_192),
            //#endregion forms/rich-editor/markdown-editor-5
        ))
    }
}

pub mod default {
    use crate::models::Order;
    use halogen::form::*;
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/rich-editor/markdown-editor-6
            MarkdownEditor::new(Order::notes).default("**Gift wrap:** no"),
            //#endregion forms/rich-editor/markdown-editor-6
        ))
    }
}

pub mod default_2 {
    use crate::models::{Order, User};
    use halogen::form::*;
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/rich-editor/markdown-editor-7
            MarkdownEditor::new(Order::notes)
                .default_with(|user: &User| format!("Taken by {}.", user.name)),
            //#endregion forms/rich-editor/markdown-editor-7
        ))
    }
}
