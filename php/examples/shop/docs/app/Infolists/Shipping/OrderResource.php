<?php

declare(strict_types=1);

namespace Docs\Infolists\Shipping;

use App\Admin\Actions\MarkAsShipped;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Resource;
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

    public function form(Columns $order): Form
    {
        return Form::make([TextInput::make($order->number)->required()]);
    }

    // #region infolists/entry-basics/19
    public function viewHeaderActions(Columns $order): array
    {
        return [MarkAsShipped::class];
    }

    public function infolist(Columns $order): Infolist
    {
        return Infolist::make([
            Section::make('Shipping')
                ->headerActions([MarkAsShipped::class])
                ->schema([
                    TextEntry::make($order->shipped_at)->dateTime()->placeholder('Not shipped yet'),
                    TextEntry::make($order->shipping_country)->label('Ships to'),
                ]),
        ]);
    }
    // #endregion infolists/entry-basics/19

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->number)]);
    }
}
