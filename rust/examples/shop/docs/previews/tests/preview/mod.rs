//! A free table or infolist builder's scene, which goes into a resource of its model,
//! since only a resource names the relations of its relationship columns and entries.

macro_rules! preview {
    (table: $model:ident, $policy:ident, $table:expr) => {{
        use crate::common::list_scene;
        use app::models::User;
        use halogen::form::Form;
        use halogen::table::Table;

        // The resource's code calls its policy with its own bindings, which an argument's
        // span can't see.
        type Policy = $policy;
        #[halogen::resource(model = $model, policy = Policy, user = User)]
        impl halogen::ResourceHooks for Preview {
            fn form(form: Form<$model>) -> Form<$model> {
                form
            }

            fn table(table: Table<$model>) -> Table<$model> {
                let build = $table;
                build(table)
            }
        }
        list_scene::<Preview>()
    }};
    (seen table: $model:ident, $policy:ident, $table:expr) => {{
        let build = $table;
        crate::common::seen_list_scene(
            preview!(table: $model, $policy, $table),
            build(halogen::table::Table::<$model>::new()),
        )
    }};
    (infolist: $model:ident, $policy:ident, $infolist:expr) => {{
        use crate::common::infolist_scene;
        use app::models::User;
        use halogen::entries::Infolist;
        use halogen::form::Form;
        use halogen::table::Table;

        // The resource's code calls its policy with its own bindings, which an argument's
        // span can't see.
        type Policy = $policy;
        #[halogen::resource(model = $model, policy = Policy, user = User)]
        impl halogen::ResourceHooks for Preview {
            fn infolist(infolist: Infolist<$model>) -> Infolist<$model> {
                $infolist(infolist)
            }

            fn form(form: Form<$model>) -> Form<$model> {
                form
            }

            fn table(table: Table<$model>) -> Table<$model> {
                table
            }
        }
        infolist_scene::<Preview>()
    }};
}

pub(crate) use preview;
