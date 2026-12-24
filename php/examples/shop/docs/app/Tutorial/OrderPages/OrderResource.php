<?php

declare(strict_types=1);

namespace Docs\Tutorial\OrderPages;

use App\Admin\RelationManagers\OrderItems;
use App\Enums\OrderStatus;
use App\Models\Order;
use Docs\Tutorial\Orders\OrderResource as OrderList;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Flex;
use Halogen\Form\Section;
use Halogen\Schema\ContainerSize;
use Halogen\Table\Table;

class OrderResource extends OrderList
{
    /** @param Columns<Order> $order */
    public function table(Columns $order): Table
    {
        return parent::table($order)
            // #region getting-started/tutorial-orders/view-page-2
            ->recordActions([
                ActionGroup::make([ViewAction::make(), EditAction::make(), DeleteAction::make()]),
            ]);
        // #endregion getting-started/tutorial-orders/view-page-2
    }

    /** @param Columns<Order> $order */
    // #region getting-started/tutorial-orders/view-page-1
    public function infolist(Columns $order): Infolist
    {
        return Infolist::make([
            Flex::make()->from(ContainerSize::ThreeXl)->schema([
                Section::make('Order')->columns(2)->schema([
                    TextEntry::make($order->number)->prefix('#'),
                    TextEntry::relationship($order->customer->name)->label('Customer'),
                    TextEntry::make($order->total)->money('USD'),
                    TextEntry::make($order->shipping_country),
                    TextEntry::make($order->placed_at)->label('Placed')->dateTime(),
                    TextEntry::make($order->notes)->placeholder('No notes')->columnSpanFull(),
                ]),
                Section::make('Status')->withoutGrow()->schema([
                    TextEntry::make($order->status)
                        ->badge()
                        ->labels(OrderStatus::labels())
                        ->colors(OrderStatus::colors()),
                    TextEntry::make($order->shipped_at)->label('Shipped')->since()->placeholder('Not shipped'),
                ]),
            ]),
        ]);
    }
    // #endregion getting-started/tutorial-orders/view-page-1

    // #region getting-started/tutorial-orders/view-page-6
    public function relationManagers(): array
    {
        return [OrderItems::class];
    }
    // #endregion getting-started/tutorial-orders/view-page-6
}
