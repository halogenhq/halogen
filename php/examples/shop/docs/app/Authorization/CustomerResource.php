<?php

declare(strict_types=1);

namespace Docs\Authorization;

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

    // #region users-and-access/authorization/authorization-2
    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->phone)->tel()->nullable()->maxLength(32)->visibleFor('viewPhone'),
        ]);
    }
    // #endregion users-and-access/authorization/authorization-2

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->sortable()->searchable(),
        ]);
    }
}
