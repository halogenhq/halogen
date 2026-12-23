<?php

declare(strict_types=1);

namespace Docs\Pages\Spending;

// #region tables/column-basics/1
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Alignment;
use Halogen\Schema\ContainerSize;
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
            TextColumn::make($customer->name)->sortable()->searchable(),
            TextColumn::make($customer->phone)->toggleableHiddenByDefault(),
            TextColumn::make($customer->country)->sortable()->visibleFrom(ContainerSize::Md),
            TextColumn::count($customer->orders)->label('Orders')->alignment(Alignment::End)->sortable(),
            TextColumn::sum($customer->orders->total)
                ->label('Spent')
                ->money('USD')
                ->headerTooltip('Every order’s total, shipping included')
                ->visibleFor('viewRevenue'),
            TextColumn::make($customer->created_at)->label('Customer since')->date()->sortable()->toggleable(),
        ]);
    }
}
// #endregion tables/column-basics/1
