<?php

declare(strict_types=1);

namespace Docs\Pages\Focused;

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
            TextInput::make($customer->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->searchable(),
        ]);
    }

    // #region resources/pages/view-page-without-record-navigation
    public function hasRecordNavigation(): bool
    {
        return false;
    }
    // #endregion resources/pages/view-page-without-record-navigation

    // #region resources/editing-records/unchecked
    public function hasVersionCheck(): bool
    {
        return false;
    }
    // #endregion resources/editing-records/unchecked
}
