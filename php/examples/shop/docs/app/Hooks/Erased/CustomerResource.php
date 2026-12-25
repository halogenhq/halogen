<?php

declare(strict_types=1);

namespace Docs\Hooks\Erased;

// #region resources/lifecycle-hooks/replacing-writes-2
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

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
            TextColumn::make($customer->name)->sortable()->searchable(),
        ]);
    }

    #[\Override]
    public function deleteRecord(Model $customer): bool
    {
        return $customer->forceFill([
            'name' => 'Erased customer',
            'email' => "erased-{$customer->id}@shop.invalid",
            'phone' => null,
        ])->save();
    }
}
// #endregion resources/lifecycle-hooks/replacing-writes-2
