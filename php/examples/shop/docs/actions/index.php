<?php

declare(strict_types=1);

use App\Admin\Actions\MarkAsShipped;
use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Actions\CancelOrder;
use Docs\Actions\DownloadPackingSlip;
use Docs\Actions\ResendConfirmation;
use Halogen\Action\ActionGroup;
use Halogen\Action\Definition;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Schema\ActionSize;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\DropdownPlacement;
use Halogen\Schema\Icon;
use Halogen\Schema\IconPosition;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);
$customer = new Columns(Customer::class);

return [
    'actions/index/write-an-action-3' => (function () use ($order): Table {
        // #region actions/index/write-an-action-3
        return Table::make([
            TextColumn::make($order->number),
            TextColumn::make($order->shipping_country),
        ])->recordActions([
            MarkAsShipped::class,
            ActionGroup::make([
                CancelOrder::class, // [!code ++]
                EditAction::make(),
                DeleteAction::make(),
            ]),
        ]);
        // #endregion actions/index/write-an-action-3
    })(),
    'actions/placing-actions/1' => (function () use ($order): Table {
        // #region actions/placing-actions/1
        return Table::make([
            TextColumn::make($order->number),
            TextColumn::make($order->shipping_country),
        ])->recordActions([
            MarkAsShipped::class,
            ActionGroup::make([
                ActionGroup::make([
                    UrlAction::make('Open customer')
                        ->icon(Icon::User)
                        ->urlUsing(fn (Order $order): ?string => $order->customer === null ? null : CustomerResource::editUrl($order->customer)),
                ])->label('Customer'),
                EditAction::make(),
                DeleteAction::make(),
            ]),
        ]);
        // #endregion actions/placing-actions/1
    })(),
    'actions/index/group-trigger' => (function () use ($order): Table {
        // #region actions/index/group-trigger
        return Table::make([
            TextColumn::make($order->number),
            TextColumn::make($order->shipping_country),
        ])->recordActions([
            ActionGroup::make([DownloadPackingSlip::class, ResendConfirmation::class])
                ->label('Documents')
                ->icon(Icon::Files)
                ->button(),
        ]);
        // #endregion actions/index/group-trigger
    })(),
    'actions/index/group-menu' => (function () use ($order): Table {
        // #region actions/index/group-menu
        return Table::make([
            TextColumn::make($order->number),
            TextColumn::make($order->shipping_country),
        ])->recordActions([
            ActionGroup::make([DownloadPackingSlip::class, ResendConfirmation::class])
                ->dropdownPlacement(DropdownPlacement::BottomStart)
                ->maxHeight(240),
        ]);
        // #endregion actions/index/group-menu
    })(),
    'actions/index/button-group' => (function () use ($order): Table {
        // #region actions/index/button-group
        return Table::make([
            TextColumn::make($order->number),
            TextColumn::make($order->shipping_country),
        ])->recordActions([
            ActionGroup::make([
                MarkAsShipped::using(fn (Definition $action) => $action->label('Ship')),
                ActionGroup::make([DownloadPackingSlip::class, ResendConfirmation::class]),
            ])->buttonGroup(),
        ]);
        // #endregion actions/index/button-group
    })(),
    'actions/index/trigger-label' => [
        // #region actions/index/trigger-label
        MarkAsShipped::using(fn (Definition $action) => $action
            ->label('Ship')
            ->icon(Icon::PackageCheck)
            ->color(Color::Success)),
        // #endregion actions/index/trigger-label
    ],
    'actions/index/trigger-styles' => [
        // #region actions/index/trigger-styles
        MarkAsShipped::using(fn (Definition $action) => $action->label('Ship')->button()),
        ResendConfirmation::using(fn (Definition $action) => $action->label('Resend')->link()),
        DownloadPackingSlip::using(fn (Definition $action) => $action
            ->iconButton()
            ->tooltip('Download the packing slip as CSV')),
        UrlAction::make('Open customer')
            ->icon(Icon::User)
            ->urlUsing(fn (Order $order): ?string => $order->customer === null ? null : CustomerResource::editUrl($order->customer))
            ->badge(),
        // #endregion actions/index/trigger-styles
    ],
    'actions/index/trigger-size' => [
        // #region actions/index/trigger-size
        MarkAsShipped::using(fn (Definition $action) => $action
            ->button()
            ->outlined()
            ->size(ActionSize::Xs)
            ->iconPosition(IconPosition::After)),
        // #endregion actions/index/trigger-size
    ],
    'actions/index/labeled-from' => (function () use ($order): Table {
        // #region actions/index/labeled-from
        return Table::make([
            TextColumn::make($order->number),
            TextColumn::make($order->shipping_country),
        ])->recordActions([
            MarkAsShipped::using(fn (Definition $action) => $action->button()->labeledFrom(ContainerSize::Md)),
        ]);
        // #endregion actions/index/labeled-from
    })(),
    'actions/index/count-badge' => [
        // #region actions/index/count-badge
        MarkAsShipped::using(fn (Definition $action) => $action->countBadge(new NavigationBadge('Beta', Color::Info))),
        // #endregion actions/index/count-badge
    ],
    'actions/placing-actions/url-actions-5' => [
        // #region actions/placing-actions/url-actions-5
        UrlAction::make('Drafts')
            ->icon(Icon::Pencil)
            ->badge()
            ->color(Color::Gray)
            ->url(ProductResource::indexUrl(['filter' => ['status' => ProductStatus::Draft->value]]))
            ->visibleFor('create')
            ->countBadgeUsing(function (): ?NavigationBadge {
                $drafts = (new ProductResource)->scopedQuery()->where('status', ProductStatus::Draft)->count();

                return $drafts === 0 ? null : new NavigationBadge((string) $drafts);
            }),
        // #endregion actions/placing-actions/url-actions-5
    ],
    'actions/placing-actions/url-actions-1' => (function () use ($customer): Table {
        // #region actions/placing-actions/url-actions-1
        return Table::make([
            TextColumn::make($customer->name),
            TextColumn::make($customer->country),
        ])->recordActions([
            UrlAction::make('Email')
                ->icon(Icon::Mail)
                ->urlUsing(fn (Customer $customer): string => "mailto:{$customer->email}"),
            ActionGroup::make([
                UrlAction::make('New order')
                    ->icon(Icon::ShoppingCart)
                    ->urlUsing(fn (Customer $customer): string => OrderResource::createUrl(['fill' => [
                        'customer_id' => $customer->id,
                        'shipping_country' => $customer->country,
                    ]])),
                EditAction::make(),
                DeleteAction::make(),
            ]),
        ]);
        // #endregion actions/placing-actions/url-actions-1
    })(),
    'actions/index/new-tab' => [
        // #region actions/index/new-tab
        UrlAction::make('Track parcel')
            ->icon(Icon::MapPin)
            ->urlUsing(fn (Order $order): string => "https://carrier.example/track/{$order->number}")
            ->visibleUsing(fn (Order $order): bool => $order->status === OrderStatus::Shipped)
            ->openUrlInNewTab(),
        // #endregion actions/index/new-tab
    ],
    'actions/placing-actions/url-actions-3' => [
        // #region actions/placing-actions/url-actions-3
        UrlAction::make('Add product')
            ->icon(Icon::Plus)
            ->urlUsing(fn (Category $category): string => ProductResource::createUrl(['fill' => ['category_id' => $category->id]]))
            ->visibleFor('create', Product::class),
        // #endregion actions/placing-actions/url-actions-3
    ],
];
