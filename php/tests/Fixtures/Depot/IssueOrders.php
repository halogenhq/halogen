<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Action\CreateAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<DepotIssue, Order> */
final class IssueOrders extends RelationManager
{
    public function relationship(Columns $issue): Relation
    {
        return $issue->orders;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->reference)->required(),
            TextInput::make($order->email)->email()->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->reference)->searchable()->sortable(), TextColumn::make($order->email)]);
    }

    public function export(Columns $order): Exporter
    {
        return Exporter::make()->withoutDefaultSelection();
    }

    public function import(Columns $order): Importer
    {
        return Importer::make([ImportColumn::make($order->reference)->requiredMapping(), ImportColumn::make($order->email)->requiredMapping()]);
    }

    public function headerActions(Columns $columns): array
    {
        return [CreateAction::make()];
    }
}
