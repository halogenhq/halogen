<?php

declare(strict_types=1);

namespace Docs\Forms\CheckboxList;

// #region forms/checkbox-list/3
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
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
            CheckboxList::make($customer->newsletters)->options([
                'new_arrivals' => "What's new this week",
                'offers' => 'Sales and coupons',
            ]),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name),
        ]);
    }
}
// #endregion forms/checkbox-list/3
