//! The samples of docs/tables/searching.md.

pub mod pagination;
pub mod sort;

pub mod make_column_searchable {
    //#region tables/search/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                TextColumn::new(Order::number).searchable(),
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .searchable(),
                TextColumn::new(Order::total).money("USD"),
            ))
        }
    }
    //#endregion tables/search/1
}

pub mod extra_fields {
    use crate::models::Order;
    use halogen::table::{Table, TextColumn};
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/searching/extra-fields
        table
            .columns([TextColumn::new(Order::number).searchable()])
            .searchable((Order::id, Order::shipping_country))
        //#endregion tables/searching/extra-fields
    }
}

pub mod search_whole_input {
    use crate::models::Order;
    use halogen::table::{Table, TextColumn};
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/search/2
        table
            .columns([TextColumn::new(Order::notes).searchable()])
            .without_split_search_terms()
        //#endregion tables/search/2
    }
}

pub mod word_box_pace_search {
    use crate::models::Order;
    use halogen::table::{Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/search/3
        table
            .columns((
                TextColumn::new(Order::number).searchable(),
                TextColumn::new(Order::notes).searchable(),
            ))
            .search_placeholder("Search by order number or note")
        //#endregion tables/search/3
    }
}

pub mod search_delay {
    use crate::models::Order;
    use halogen::table::{Table, TextColumn};
    use std::time::Duration;
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/searching/debounce
        table
            .columns([TextColumn::new(Order::number).searchable()])
            .search_debounce(Duration::from_millis(250))
        //#endregion tables/searching/debounce
    }
}

pub mod search_on_blur {
    use crate::models::Order;
    use halogen::table::{Table, TextColumn};
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/searching/on-blur
        table
            .columns([TextColumn::new(Order::number).searchable()])
            .search_on_blur()
        //#endregion tables/searching/on-blur
    }
}

pub mod ignore_case_accents {
    //#region tables/search/4
    use laravel::db::{Driver, Transaction};

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        if tx.driver() == Driver::Postgres {
            tx.query("CREATE EXTENSION IF NOT EXISTS unaccent")
                .statement()
                .await?;
        }
        Ok(())
    }
    //#endregion tables/search/4
}

pub mod ignore_case_accents_2 {
    use crate::models::Product;
    use halogen::table::{Table, TextColumn};
    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/search/5
            TextColumn::new(Product::sku)
                .searchable()
                .without_search_folding(),
            //#endregion tables/search/5
        ])
    }
}

pub mod give_column_own_search {
    use crate::models::Customer;
    use halogen::table::{Table, TextColumn};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/search/6
            TextColumn::new(Customer::email)
                .searchable_individually()
                .without_global_search(),
            TextColumn::new(Customer::phone).searchable_individually(),
            //#endregion tables/search/6
        ))
    }
}

pub mod search_related_records_column {
    use crate::models::{Customer, Order};
    use halogen::table::{Table, TextColumn};
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/search/7
        table
            .columns([TextColumn::new(Order::number).searchable()])
            .searchable((Order::id, (Order::customer, Customer::email)))
        //#endregion tables/search/7
    }
}

pub mod trigram {
    use crate::models::Customer;
    use halogen::table::{SearchMode, Table, TextColumn};
    fn table(table: Table<Customer>) -> Table<Customer> {
        //#region tables/search/8
        table
            .columns([TextColumn::new(Customer::email).searchable()])
            .search_mode(SearchMode::Trigram)
        //#endregion tables/search/8
    }
}

pub mod trigram_2 {
    //#region tables/search/9
    use laravel::db::{Driver, Transaction};

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        if tx.driver() != Driver::Postgres {
            return Ok(());
        }
        for statement in [
            "CREATE EXTENSION IF NOT EXISTS pg_trgm",
            "CREATE OR REPLACE FUNCTION immutable_unaccent(text) RETURNS text \
             LANGUAGE sql IMMUTABLE PARALLEL SAFE STRICT \
             AS $$ SELECT public.unaccent('public.unaccent'::regdictionary, $1) $$",
            "CREATE INDEX customers_email_trigram ON customers \
             USING gin (immutable_unaccent(email) gin_trgm_ops)",
            "ANALYZE customers",
        ] {
            tx.query(statement).statement().await?;
        }
        Ok(())
    }
    //#endregion tables/search/9
}

pub mod fulltext {
    use crate::models::Product;
    use halogen::table::{SearchMode, Table};
    fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/search/10
        table
            .searchable((Product::name, Product::description))
            .search_mode(SearchMode::FullText)
            .search_language("english")
        //#endregion tables/search/10
    }
}

pub mod fulltext_2 {
    //#region tables/search/11
    use laravel::db::{Driver, Transaction};

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        let columns = ["name", "description"];
        match tx.driver() {
            Driver::Postgres => {
                tx.schema()
                    .alter("products", |table| {
                        table.full_text(columns).language("english");
                    })
                    .await
            }
            Driver::MySql | Driver::MariaDb => {
                tx.schema()
                    .alter("products", |table| {
                        table.full_text(columns);
                    })
                    .await
            }
            Driver::Sqlite => {
                for statement in [
                    "CREATE VIRTUAL TABLE products_fts USING fts5(name, description, \
                     content = 'products', content_rowid = 'id', \
                     tokenize = 'unicode61 remove_diacritics 2')",
                    "CREATE TRIGGER products_fts_insert AFTER INSERT ON products BEGIN \
                     INSERT INTO products_fts (rowid, name, description) \
                     VALUES (new.id, new.name, new.description); END",
                    "CREATE TRIGGER products_fts_delete AFTER DELETE ON products BEGIN \
                     INSERT INTO products_fts (products_fts, rowid, name, description) \
                     VALUES ('delete', old.id, old.name, old.description); END",
                    "CREATE TRIGGER products_fts_update AFTER UPDATE ON products BEGIN \
                     INSERT INTO products_fts (products_fts, rowid, name, description) \
                     VALUES ('delete', old.id, old.name, old.description); \
                     INSERT INTO products_fts (rowid, name, description) \
                     VALUES (new.id, new.name, new.description); END",
                    "INSERT INTO products_fts (products_fts) VALUES ('rebuild')",
                ] {
                    tx.query(statement).statement().await?;
                }
                Ok(())
            }
        }
    }
    //#endregion tables/search/11
}

pub mod stored_vector {
    use crate::models::Product;
    use halogen::table::{SearchMode, Table};
    fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/search/stored-vector
        table
            .searchable((Product::name, Product::description))
            .search_mode(SearchMode::FullText)
            .search_language("english")
            .search_vector()
        //#endregion tables/search/stored-vector
    }
}

pub mod stored_vector_migration {
    //#region tables/search/stored-vector-migration
    use laravel::db::{Driver, Transaction};

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        if tx.driver() != Driver::Postgres {
            return Ok(());
        }
        for statement in [
            "ALTER TABLE products ADD COLUMN search_vector tsvector GENERATED ALWAYS AS (\
             to_tsvector('english', coalesce(name, '')) \
             || to_tsvector('english', coalesce(description, ''))) STORED",
            "CREATE INDEX products_search_vector ON products USING gin (search_vector)",
        ] {
            tx.query(statement).statement().await?;
        }
        Ok(())
    }
    //#endregion tables/search/stored-vector-migration
}

pub mod search_through_a_closure {
    use crate::models::{Order, User};
    use halogen::table::{Table, TextColumn};
    use laravel::db::{Builder, any};
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/search/13
        table
            .columns([TextColumn::new(Order::number)])
            .search_placeholder("Search by order number or note")
            .search_with(|query: Builder<Order>, _user: &User, search: &str| {
                query.filter(any([
                    Order::number.eq(search),
                    Order::notes.like(format!("%{search}%")),
                ]))
            })
        //#endregion tables/search/13
    }
}
