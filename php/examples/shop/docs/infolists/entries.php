<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Infolists\Entries\ProductResource;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Entries\CodeEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Grid;
use Halogen\Form\Section;
use Halogen\Schema\Alignment;
use Halogen\Schema\Icon;
use Halogen\Schema\Language;
use Halogen\Schema\Operation;

$customer = new Columns(Customer::class);
$order = new Columns(Order::class);
$product = new Columns(Product::class);

return [
    'infolists/entry-basics/1' => (new ProductResource)->infolist($product),
    'infolists/entry-basics/2' => Infolist::make([
        // #region infolists/entry-basics/2
        TextEntry::make($product->sku)->label('SKU'),
        // #endregion infolists/entry-basics/2
    ]),
    'infolists/entries/hidden-label' => Infolist::make([
        // #region infolists/entries/hidden-label
        TextEntry::make($product->name)->hiddenLabel(),
        // #endregion infolists/entries/hidden-label
    ]),
    'infolists/entries/inline-label' => Infolist::make([
        // #region infolists/entries/inline-label
        TextEntry::make($product->price)->money('USD')->inlineLabel(),
        TextEntry::make($product->stock)->numeric(0)->inlineLabel(),
        // #endregion infolists/entries/inline-label
    ]),
    'infolists/entry-basics/3' => Infolist::make([
        // #region infolists/entry-basics/3
        TextEntry::make($order->shipped_at)->dateTime()->placeholder('Not shipped yet'),
        // #endregion infolists/entry-basics/3
    ]),
    'infolists/entries/helper-text' => Infolist::make([
        // #region infolists/entries/helper-text
        TextEntry::make($product->stock)->numeric(0)->helperText('Reordered below 10 units.'),
        // #endregion infolists/entries/helper-text
    ]),
    'infolists/entries/tooltip' => Infolist::make([
        // #region infolists/entries/tooltip
        TextEntry::make($product->stock)->numeric(0)->tooltip("Units on the warehouse's shelf"),
        // #endregion infolists/entries/tooltip
    ]),
    'infolists/entries/tooltip-of-record' => Infolist::make([
        // #region infolists/entries/tooltip-of-record
        TextEntry::make($order->number)->tooltipUsing(fn (Order $order): ?string => $order->notes),
        // #endregion infolists/entries/tooltip-of-record
    ]),
    'infolists/entry-basics/7' => Infolist::make([
        // #region infolists/entry-basics/7
        TextEntry::make($customer->email)
            ->urlUsing(fn (Customer $customer): string => "mailto:{$customer->email}"),
        // #endregion infolists/entry-basics/7
    ]),
    'infolists/entries/new-tab' => Infolist::make([
        // #region infolists/entries/new-tab
        TextEntry::make($product->slug)
            ->label('Store page')
            ->urlUsing(fn (Product $product): string => "https://shop.example.com/products/{$product->slug}")
            ->openUrlInNewTab(),
        // #endregion infolists/entries/new-tab
    ]),
    'infolists/entries/suffix-url-action' => Infolist::make([
        // #region infolists/entries/suffix-url-action
        TextEntry::make($product->name)->suffixAction(
            UrlAction::make('Preview')
                ->icon(Icon::ExternalLink)
                ->urlUsing(fn (Product $product): string => "https://shop.example.com/products/{$product->slug}?preview=1")
                ->openUrlInNewTab(),
        ),
        // #endregion infolists/entries/suffix-url-action
    ]),
    'infolists/entries/header-url-action' => Infolist::make([
        // #region infolists/entries/header-url-action
        Section::make('Customer')
            ->headerActions([
                UrlAction::make('Open customer')
                    ->urlUsing(fn (Order $order): string => "/admin/customers/{$order->customer_id}/edit"),
            ])
            ->schema([TextEntry::make($order->shipping_country)->label('Ships to')]),
        // #endregion infolists/entries/header-url-action
    ]),
    'infolists/entry-basics/16' =>
        // #region infolists/entry-basics/16
        Infolist::make([
            TextEntry::make($product->name),
            TextEntry::make($product->sku)->label('SKU'),
            TextEntry::make($product->stock)->numeric(0),
        ])->columns(3)
    // #endregion infolists/entry-basics/16
    ,
    'infolists/entry-basics/4' =>
        // #region infolists/entry-basics/4
        Infolist::make([
            TextEntry::make($product->name)->columnSpan(2),
            TextEntry::make($product->price)->money('USD')->columnSpan(1),
        ])->columns(3)
    // #endregion infolists/entry-basics/4
    ,
    'infolists/entries/column-span-full' => Infolist::make([
        // #region infolists/entries/column-span-full
        Grid::make()->schema([
            TextEntry::make($order->number),
            TextEntry::make($order->total)->money('USD'),
            TextEntry::make($order->notes)->columnSpanFull(),
        ]),
        // #endregion infolists/entries/column-span-full
    ]),
    'infolists/entries/responsive' =>
        // #region infolists/entries/responsive
        Infolist::make([
            TextEntry::make($product->name)->columnSpan(['default' => 1, 'lg' => 2]),
            TextEntry::make($product->price)->money('USD')->columnSpan(1),
        ])->columns(['default' => 1, 'lg' => 3])
    // #endregion infolists/entries/responsive
    ,
    'infolists/entry-basics/5' =>
        // #region infolists/entry-basics/5
        Infolist::make([
            TextEntry::make($product->name)->columnSpan(1)->columnStart(2),
            TextEntry::make($product->sku)->label('SKU')->columnSpan(1),
        ])->columns(3)
    // #endregion infolists/entry-basics/5
    ,
    'infolists/entry-basics/6' => Infolist::make([
        // #region infolists/entry-basics/6
        TextEntry::make($product->sku)->label('SKU')->columnSpan(1),
        TextEntry::make($product->name)->columnSpan(1)->columnOrder(-1),
        // #endregion infolists/entry-basics/6
    ]),
    'infolists/entries/alignment' => Infolist::make([
        // #region infolists/entries/alignment
        TextEntry::make($order->total)->money('USD')->alignment(Alignment::End),
        // #endregion infolists/entries/alignment
    ]),
    'infolists/entry-basics/10' => Infolist::make([
        // #region infolists/entry-basics/10
        TextEntry::make($product->cost)->money('USD')->visibleFor('viewCost'),
        // #endregion infolists/entry-basics/10
    ]),
    'infolists/entry-basics/12' => Infolist::make([
        // #region infolists/entry-basics/12
        TextEntry::make($order->shipped_at)
            ->dateTime()
            ->visibleUsing(fn (Order $order): bool => $order->shipped_at !== null),
        // #endregion infolists/entry-basics/12
    ]),
    'infolists/entry-basics/18' => Infolist::make([
        // #region infolists/entry-basics/18
        Section::make('Purchasing')
            ->visibleFor('viewCost')
            ->visibleUsing(fn (Product $product): bool => $product->cost !== null)
            ->schema([
                TextEntry::make($product->cost)->money('USD'),
                TextEntry::computed('margin', fn (Product $product): ?string => $product->cost === null
                    ? null
                    : bcsub($product->price, $product->cost, 2))->money('USD'),
            ]),
        // #endregion infolists/entry-basics/18
    ]),
    'infolists/entry-basics/17' => Infolist::make([
        // #region infolists/entry-basics/17
        TextEntry::make($product->name)->columnSpanFull(),
        Section::make('Search engines')
            ->lazy()
            ->collapsible()
            ->schema([
                TextEntry::make($product->keywords)->separator(',')->badge(),
                CodeEntry::make($product->structured_data)->language(Language::Json),
            ]),
        // #endregion infolists/entry-basics/17
    ]),
    'infolists/entries/visible-on' => Infolist::make([
        // #region infolists/entries/visible-on
        TextEntry::make($order->shipped_at)
            ->dateTime()
            ->placeholder('Not shipped yet')
            ->visibleOn(Operation::Edit),
        // #endregion infolists/entries/visible-on
    ]),
];
