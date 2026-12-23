<?php

declare(strict_types=1);

namespace Docs\Tutorial\Customers;

// #region getting-started/tutorial-orders/customers-3
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
class CustomerResource extends Resource
{
    protected string $model = Customer::class;

    public function navigationIcon(): Icon
    {
        return Icon::Users;
    }

    public function navigationGroup(): string
    {
        return 'Sales';
    }

    public function navigationSort(): int
    {
        return 2;
    }

    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->phone)->tel()->nullable()->maxLength(32),
            TextInput::make($customer->country)->required()->maxLength(100),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->description($customer->email)->sortable()->searchable(),
            TextColumn::make($customer->country)->sortable(),
            TextColumn::make($customer->created_at)->label('Customer since')->date()->sortable(),
        ]);
    }
}
// #endregion getting-started/tutorial-orders/customers-3
