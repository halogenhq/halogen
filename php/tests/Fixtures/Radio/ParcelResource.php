<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Radio;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\HasNavigationBadge;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Resource;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Board;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderStatus;
use Halogen\Tests\Fixtures\Depot\Pack;

/** @extends \Halogen\Resource<Order> */
final class ParcelResource extends Resource implements HasNavigationBadge
{
    protected string $model = Order::class;

    public function slug(): string
    {
        return 'parcels';
    }

    public function navigationBadge(): NavigationBadge
    {
        return new NavigationBadge((string) $this->scopedQuery()->where('status', OrderStatus::Open)->count());
    }

    public function tenantOwnershipRelationship(Columns $order): Relation
    {
        return $order->publication;
    }

    public function recordTitle(Columns $order): Column
    {
        return $order->reference;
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
        return Table::make([TextColumn::make($order->reference)->sortable(), TextInputColumn::make($order->email)])->defaultSort($order->total)->withoutPagination()->reorderable($order->total)->recordUrlUsing(fn (Order $order): string => "/parcels/{$order->reference}")->board(Board::make($order->email)->columns(['desk@example.com' => 'Desk']))
            ->tabs([Tab::make('open')->filter($order->status, OrderStatus::Open)->badgeCount(), Tab::make('all')])
            ->toolbarActions([Pack::class])
            ->poll(30)
            ->autoRefresh()
            ->liveOnChannel(ParcelPlaced::class, 'parcels.{tenant}');
    }

    public function headerWidgets(): array
    {
        return [ParcelFigures::make()->live(Order::class)->poll(30)];
    }

    public function import(Columns $order): Importer
    {
        return Importer::make([ImportColumn::make($order->reference)->requiredMapping(), ImportColumn::make($order->email)->requiredMapping()])->chunkSize(2);
    }
}
