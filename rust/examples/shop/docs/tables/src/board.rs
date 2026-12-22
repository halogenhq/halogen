//! The samples of docs/tables/board.md.

pub mod show_orders_on_a_board {
    //#region tables/board/1
    use halogen::form::{Form, Select};
    use halogen::table::{Board, Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((Select::new(Order::status).enum_options().required(),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((
                    TextColumn::new(Order::number).card_title(),
                    TextColumn::new(Order::shipping_country).card_badge(),
                    TextColumn::new(Order::total).money("USD").card_meta(),
                ))
                .board(Board::new(Order::status))
        }
    }
    //#endregion tables/board/1
}

pub mod choose_the_columns {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        let table = table.columns((TextColumn::new(Order::number),));
        //#region tables/board/columns
        table.board(Board::new(Order::status).columns([
            OrderStatus::Pending,
            OrderStatus::Processing,
            OrderStatus::Shipped,
        ]))
        //#endregion tables/board/columns
    }
}

pub mod group_by_a_relationship {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        let table = table.columns((TextColumn::new(Product::name),));
        //#region tables/board/relationship
        table.board(Board::relationship(Product::category_id, Category::name))
        //#endregion tables/board/relationship
    }
}

pub mod color_the_headings {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        let table = table.columns((TextColumn::new(Order::number),));
        //#region tables/board/colors
        use halogen::HasColor;

        table.board(Board::new(Order::status).colors(OrderStatus::colors()))
        //#endregion tables/board/colors
    }
}

pub mod add_icons_to_the_headings {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        let table = table.columns((TextColumn::new(Order::number),));
        //#region tables/board/icons
        use halogen::HasIcon;

        table.board(Board::new(Order::status).icons(OrderStatus::icons()))
        //#endregion tables/board/icons
    }
}

pub mod refuse_a_move {
    //#region tables/board/can-move
    use halogen::table::{Board, Table};
    use laravel::auth::Access;

    use crate::models::{Order, OrderStatus, User};

    fn table(table: Table<Order>) -> Table<Order> {
        table.board(Board::new(Order::status).can_move_with(
            |_order: &Order, from, _to, user: &User| match from {
                OrderStatus::Delivered if !user.is_admin() => {
                    Access::deny("Only an admin reopens a delivered order.")
                }
                _ => Access::allow(),
            },
        ))
    }
    //#endregion tables/board/can-move
}
