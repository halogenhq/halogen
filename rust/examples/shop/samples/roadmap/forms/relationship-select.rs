// The samples of docs/rust/forms/relationship-select.md, which no target compiles.

//#region forms/relationship-select/15
Select::relationship(Order::customer_id, Customer::name)
    .table_select::<CustomerResource>()
//#endregion forms/relationship-select/15
