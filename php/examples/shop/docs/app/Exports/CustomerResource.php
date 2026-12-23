<?php

declare(strict_types=1);

namespace Docs\Exports;

use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;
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

    // #region resources/exporting/aggregates
    public function export(Columns $customer): Exporter
    {
        return Exporter::make([
            ExportColumn::make($customer->name),
            ExportColumn::count($customer->orders)->label('Orders'),
            ExportColumn::sum($customer->orders->total)->label('Spent'),
            ExportColumn::avg($customer->orders->total)->label('Average order'),
        ]);
    }
    // #endregion resources/exporting/aggregates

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
}
