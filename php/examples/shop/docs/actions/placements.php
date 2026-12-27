<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Actions\BuiltIn\OrderResource;
use Docs\BulkActions\MarkSelectedAsShipped;
use Docs\Modals\Restock;
use Docs\Modals\TakePhoneOrder;
use Halogen\Action\ActionGroup;
use Halogen\Action\Definition;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);
$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

return [
    'actions/modals/slide-over' => [
        // #region actions/modals/slide-over
        Restock::using(fn (Definition $action) => $action->slideOver()),
        // #endregion actions/modals/slide-over
    ],
    'actions/modals/long-form' => (function () use ($customer): Table {
        // #region actions/modals/long-form
        return Table::make([
            TextColumn::make($customer->name),
        ])->recordActions([
            TakePhoneOrder::using(fn (Definition $action) => $action->withoutClosingByClickingAway()),
        ]);
        // #endregion actions/modals/long-form
    })(),
    'actions/reference/built-in-actions-1' => (new OrderResource)->table($order),
    'actions/reference/built-in-actions-2' => (function () use ($product): Table {
        // #region actions/reference/built-in-actions-2
        return Table::make([
            TextColumn::make($product->name),
        ])->recordActions([
            ActionGroup::make([
                EditAction::make(),
                ReplicateAction::make()
                    ->label('Duplicate as a variant')
                    ->excludedAttributes([$product->images])
                    ->mutateRecordDataUsing(fn (array $data, Product $product): array => [
                        ...$data,
                        'slug' => "{$product->slug}-variant",
                        'sku' => "{$product->sku}-V",
                        'status' => ProductStatus::Draft->value,
                    ]),
                DeleteAction::make(),
            ]),
        ]);
        // #endregion actions/reference/built-in-actions-2
    })(),
    'actions/built-in-actions/copied-items' => [
        // #region actions/built-in-actions/copied-items
        ReplicateAction::make()
            ->label('Order again')
            ->copiedItems([$order->items])
            ->mutateRecordDataUsing(fn (array $data, Order $order): array => [
                ...$data,
                'number' => "{$order->number}-2",
                'status' => OrderStatus::Pending->value,
            ]),
        // #endregion actions/built-in-actions/copied-items
    ],
    'actions/built-in-actions/customize' => [
        // #region actions/built-in-actions/customize
        DeleteAction::make()
            ->label('Discard')
            ->icon(Icon::PackageX)
            ->modalHeading('Discard this order?')
            ->modalDescription('Its invoice stays with your accountant.')
            ->modalSubmitActionLabel('Yes, discard it'),
        // #endregion actions/built-in-actions/customize
    ],
    'actions/built-in-actions/visibility' => [
        // #region actions/built-in-actions/visibility
        DeleteAction::make()->visibleUsing(fn (Product $product): bool => $product->status === ProductStatus::Draft),
        // #endregion actions/built-in-actions/visibility
    ],
    'actions/bulk-actions/2' => (function () use ($order): Table {
        // #region actions/bulk-actions/2
        return Table::make([
            TextColumn::make($order->number),
        ])->toolbarActions([
            MarkSelectedAsShipped::class,
            ActionGroup::make([DeleteBulkAction::make()]),
        ]);
        // #endregion actions/bulk-actions/2
    })(),
    'actions/bulk-actions/selectable' => (function () use ($order): Table {
        // #region actions/bulk-actions/selectable
        return Table::make([
            TextColumn::make($order->number),
        ])->paginated([10, 25, 50])
            ->maxSelectableRecords(50);
        // #endregion actions/bulk-actions/selectable
    })(),
];
