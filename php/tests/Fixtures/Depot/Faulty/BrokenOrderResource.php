<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot\Faulty;

use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Export\Csv;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Depot\DepotIssue;
use Halogen\Tests\Fixtures\Depot\Order;

/** @extends \Halogen\Resource<Order> */
final class BrokenOrderResource extends Resource
{
    protected string $model = Order::class;

    public function tenantOwnershipRelationship(Columns $order): Relation
    {
        return $order->publication;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->reference)->required(),
            TextInput::make($order->email),
            Select::make($order->packer_id)->options(['1' => 'Ada']),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->reference)]);
    }

    public function export(Columns $order): Exporter
    {
        $elsewhere = new Columns(DepotIssue::class);

        return Exporter::make([
            ExportColumn::make($order->reference),
            ExportColumn::make($order->reference),
            ExportColumn::relationship($order->packer->password),
            ExportColumn::make($elsewhere->title),
        ])->formats(new Csv, new Csv)->fileDisk('public')->queued()->timeout(90);
    }

    public function import(Columns $order): Importer
    {
        return Importer::make([
            ImportColumn::make($order->reference),
            ImportColumn::make($order->total),
            ImportColumn::make($order->email)->fallback('nobody'),
            ImportColumn::relationship($order->packer->name),
            ImportColumn::belongsToMany($order->issue->title),
        ])->csvEncoding('latin1')->resolveRecord($order->note)->options(PasswordOptions::class, fn (Columns $options): array => [
            TextInput::make($options->password)->password()->currentPassword(),
        ]);
    }
}
