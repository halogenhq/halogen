<?php

declare(strict_types=1);

namespace Docs\Tables\Columns;

// #region tables/column-basics/2
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    protected string $model = Customer::class;

    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required(),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::count($customer->orders)->label('Orders'),
        ]);
    }
}
// #endregion tables/column-basics/2
