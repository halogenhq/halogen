// The samples of docs/rust/layouts/section-and-fieldset.md, which no target compiles.

//#region layouts/section-and-fieldset/15
Group::belongs_to(Order::customer).schema(|customer: Form<Customer>| {
    customer.columns(2).components((
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel().max_length(32),
    ))
})
//#endregion layouts/section-and-fieldset/15
