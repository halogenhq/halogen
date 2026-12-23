<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\OrderItem;
use Docs\Infolists\Address;
use Halogen\Eloquent\Columns;
use Halogen\Entries\IconEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TableColumn;
use Halogen\Entries\TextEntry;
use Halogen\Schema\Alignment;
use Halogen\Schema\FontWeight;

$customer = new Columns(Customer::class);
$order = new Columns(Order::class);

return [
    'infolists/repeatable-entry/addresses' => Infolist::make([
        // #region infolists/repeatable-entry/addresses
        RepeatableEntry::make($customer->addresses)
            ->schema(Address::class, fn (Columns $address): array => [
                TextEntry::make($address->label),
                TextEntry::make($address->street),
            ]),
        // #endregion infolists/repeatable-entry/addresses
    ]),
    'infolists/repeatable-entry/1' => Infolist::make([
        // #region infolists/repeatable-entry/1
        RepeatableEntry::relationship($customer->orders)
            ->label('Orders')
            ->schema(Order::class, fn (Columns $order): array => [
                TextEntry::make($order->number)->prefix('#'),
                TextEntry::make($order->status)
                    ->badge()
                    ->labels(OrderStatus::labels())
                    ->colors(OrderStatus::colors()),
                TextEntry::make($order->total)->money('USD'),
                TextEntry::make($order->placed_at)->date(),
            ])
            ->table([
                TableColumn::make('Order'),
                TableColumn::make('Status'),
                TableColumn::make('Total')->alignment(Alignment::End)->width('8rem'),
                TableColumn::make('Placed'),
            ]),
        // #endregion infolists/repeatable-entry/1
    ]),
    'infolists/repeatable-entry/4' => Infolist::make([
        // #region infolists/repeatable-entry/4
        RepeatableEntry::make($customer->addresses)
            ->schema(Address::class, fn (Columns $address): array => [
                TextEntry::make($address->label)->hiddenLabel()->weight(FontWeight::Medium),
                IconEntry::boolean($address->primary)
                    ->labels([true => 'Primary', false => 'Other'])
                    ->iconOnly(),
                TextEntry::make($address->street)->columnSpanFull(),
                TextEntry::make($address->city),
                TextEntry::make($address->country),
            ])
            ->label('Addresses')
            ->grid(2)
            ->columns(2),
        // #endregion infolists/repeatable-entry/4
    ]),
    'infolists/repeatable-entry/7' => Infolist::make([
        // #region infolists/repeatable-entry/7
        RepeatableEntry::make($customer->addresses)
            ->schema(Address::class, fn (Columns $address): array => [
                TextEntry::make($address->label),
                TextEntry::make($address->street),
            ])
            ->label('Addresses')
            ->withoutContainer(),
        // #endregion infolists/repeatable-entry/7
    ]),
    'infolists/repeatable-entry/headings' => Infolist::make([
        // #region infolists/repeatable-entry/headings
        RepeatableEntry::make($customer->addresses)
            ->schema(Address::class, fn (Columns $address): array => [
                IconEntry::boolean($address->primary)->iconOnly(),
                TextEntry::make($address->label),
                TextEntry::make($address->street),
            ])
            ->table([
                TableColumn::make('Primary')->hiddenHeaderLabel()->width('3rem'),
                TableColumn::make('What the customer calls it')->wrapHeader()->width('8rem'),
                TableColumn::make('Street'),
            ]),
        // #endregion infolists/repeatable-entry/headings
    ]),
    'infolists/repeatable-entry/9' => Infolist::make([
        // #region infolists/repeatable-entry/9
        RepeatableEntry::relationship($order->items)
            ->schema(OrderItem::class, fn (Columns $item): array => [
                TextEntry::make($item->quantity),
                TextEntry::make($item->unit_price)->money('USD'),
            ])
            ->maxItemsForProcessing(100),
        // #endregion infolists/repeatable-entry/9
    ]),
];
