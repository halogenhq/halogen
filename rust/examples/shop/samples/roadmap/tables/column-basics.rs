// The samples of docs/rust/tables/column-basics.md, which no target compiles.

//#region tables/column-basics/18
TextColumn::new(Customer::email)
    .url_with(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
//#endregion tables/column-basics/18

//#region tables/column-basics/19
TextColumn::relationship(Order::customer, Customer::name).url_to_related()
//#endregion tables/column-basics/19
