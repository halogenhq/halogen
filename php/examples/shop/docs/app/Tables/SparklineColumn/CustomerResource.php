<?php

declare(strict_types=1);

namespace Docs\Tables\SparklineColumn;

// #region tables/sparkline-column/1
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Interval;
use Halogen\Table\SparklineColumn;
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
            TextColumn::make($customer->name),
            SparklineColumn::trend($customer->orders->placed_at)
                ->per(Interval::Month)
                ->last(12)
                ->label('Orders per month'),
        ]);
    }
}
// #endregion tables/sparkline-column/1
