<?php

declare(strict_types=1);

namespace Docs\Exports;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\ExportAction;
use Halogen\Action\ImportAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Export\Csv;
use Halogen\Export\Exporter;
use Halogen\Export\Xlsx;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Resource;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    protected string $model = Order::class;

    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function export(Columns $order): Exporter
    {
        return Exporter::make()->formats(new Csv, new Xlsx);
    }

    public function import(Columns $order): Importer
    {
        return Importer::make([ImportColumn::make($order->number)->requiredMapping()])
            ->resolveRecord($order->number)
            ->updateOnly();
    }

    // #region resources/listing-records/transfers
    public function indexHeaderActions(): array
    {
        return [ExportAction::make(), ImportAction::make()];
    }
    // #endregion resources/listing-records/transfers

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->prefix('#')->searchable(),
            TextColumn::make($order->total)->money('USD'),
        ])->tabs([
            Tab::make('all'),
            Tab::make('pending')->filter($order->status, OrderStatus::Pending),
        ]);
    }
}
