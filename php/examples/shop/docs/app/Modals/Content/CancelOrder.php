<?php

declare(strict_types=1);

namespace Docs\Modals\Content;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class CancelOrder extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    // #region actions/modals/confirmation-2
    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::CircleX)
            ->color(Color::Danger)
            ->modalHeading('Cancel this order?')
            ->content(fn (Columns $order): Infolist => Infolist::make([
                TextEntry::make($order->total)->money('USD'),
                TextEntry::make($order->shipping_country),
                TextEntry::make($order->notes),
            ]))
            ->modalSubmitActionLabel('Cancel the order');
    }
    // #endregion actions/modals/confirmation-2

    public function handle(Model $record, Input $input): null
    {
        $record->forceFill(['status' => OrderStatus::Cancelled])->save();

        return null;
    }
}
