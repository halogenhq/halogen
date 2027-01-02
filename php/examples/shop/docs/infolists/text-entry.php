<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Models\User;
use Docs\Infolists\TextEntry\CustomerResource;
use Docs\Tables\Tracking;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Files\FileVisibility;
use Halogen\Schema\Color;
use Halogen\Schema\DateFormat;
use Halogen\Schema\DateStyle;
use Halogen\Schema\FontFamily;
use Halogen\Schema\FontWeight;
use Halogen\Schema\Icon;
use Halogen\Schema\IconPosition;
use Halogen\Schema\PhoneFormat;
use Halogen\Schema\TextSize;

$customer = new Columns(Customer::class);
$order = new Columns(Order::class);
$product = new Columns(Product::class);
$user = new Columns(User::class);

return [
    'infolists/text-entry/1' => (new CustomerResource)->infolist($customer),
    'infolists/text-entry/4' => Infolist::make([
        // #region infolists/text-entry/4
        TextEntry::make($order->number)->prefix('#'),
        // #endregion infolists/text-entry/4
    ]),
    'infolists/text-entry/5' => Infolist::make([
        // #region infolists/text-entry/5
        TextEntry::make($product->stock)->numeric(0)->suffix(' units'),
        // #endregion infolists/text-entry/5
    ]),
    'infolists/text-entry/14' => Infolist::make([
        // #region infolists/text-entry/14
        TextEntry::enum($order->status)
            ->badge(),
        // #endregion infolists/text-entry/14
    ]),
    'infolists/text-entry/badge-icon' => Infolist::make([
        // #region infolists/text-entry/badge-icon
        TextEntry::enum($order->status)
            ->badge()
            ->icons(OrderStatus::icons()),
        // #endregion infolists/text-entry/badge-icon
    ]),
    'infolists/text-entry/15' => Infolist::make([
        // #region infolists/text-entry/15
        TextEntry::make($product->name)->color(Color::Success),
        // #endregion infolists/text-entry/15
    ]),
    'infolists/text-entry/color-of-record' => Infolist::make([
        // #region infolists/text-entry/color-of-record
        TextEntry::make($product->stock)->numeric(0)->colorUsing(fn (Product $product): ?Color => match (true) {
            $product->stock === 0 => Color::Danger,
            $product->stock < 10 => Color::Warning,
            default => null,
        }),
        // #endregion infolists/text-entry/color-of-record
    ]),
    'infolists/text-entry/icon-of-record' => Infolist::make([
        // #region infolists/text-entry/icon-of-record
        TextEntry::make($order->number)
            ->iconUsing(fn (Order $order): ?Icon => $order->notes === null ? null : Icon::MessageSquare),
        // #endregion infolists/text-entry/icon-of-record
    ]),
    'infolists/text-entry/11' => Infolist::make([
        // #region infolists/text-entry/11
        TextEntry::make($order->shipping_country)->label('Ships to')->icon(Icon::MapPin),
        // #endregion infolists/text-entry/11
    ]),
    'infolists/text-entry/12' => Infolist::make([
        // #region infolists/text-entry/12
        TextEntry::make($order->shipping_country)->icon(Icon::MapPin)->iconColor(Color::Success),
        // #endregion infolists/text-entry/12
    ]),
    'infolists/text-entry/13' => Infolist::make([
        // #region infolists/text-entry/13
        TextEntry::make($order->shipping_country)->icon(Icon::MapPin)->iconPosition(IconPosition::After),
        // #endregion infolists/text-entry/13
    ]),
    'infolists/text-entry/24' => Infolist::make([
        // #region infolists/text-entry/24
        TextEntry::make($product->price)->numeric(2),
        // #endregion infolists/text-entry/24
    ]),
    'infolists/text-entry/divided' => Infolist::make([
        // #region infolists/text-entry/divided
        TextEntry::make($product->stock)->numeric(1)->divideBy(12)->suffix(' dozen'),
        // #endregion infolists/text-entry/divided
    ]),
    'infolists/text-entry/25' => Infolist::make([
        // #region infolists/text-entry/25
        TextEntry::make($order->total)->money('USD'),
        // #endregion infolists/text-entry/25
    ]),
    'infolists/text-entry/money-with' => Infolist::make([
        // #region infolists/text-entry/money-with
        TextEntry::make($order->total)->moneyUsing(fn (Order $order): string => match ($order->shipping_country) {
            'United Kingdom' => 'GBP',
            'France' => 'EUR',
            default => 'USD',
        }),
        // #endregion infolists/text-entry/money-with
    ]),
    'infolists/text-entry/whole-money' => Infolist::make([
        // #region infolists/text-entry/whole-money
        TextEntry::make($order->total)->money('USD')->numeric(0),
        // #endregion infolists/text-entry/whole-money
    ]),
    'infolists/text-entry/16' => Infolist::make([
        // #region infolists/text-entry/16
        TextEntry::make($order->placed_at)->date(),
        // #endregion infolists/text-entry/16
    ]),
    'infolists/text-entry/17' => Infolist::make([
        // #region infolists/text-entry/17
        TextEntry::make($order->shipped_at)->dateTime()->placeholder('Not shipped yet'),
        // #endregion infolists/text-entry/17
    ]),
    'infolists/text-entry/18' => Infolist::make([
        // #region infolists/text-entry/18
        TextEntry::make($order->placed_at)->time(),
        // #endregion infolists/text-entry/18
    ]),
    'infolists/text-entry/clock-time' => Infolist::make([
        // #region infolists/text-entry/clock-time
        TextEntry::make($order->deliver_after)->time(),
        // #endregion infolists/text-entry/clock-time
    ]),
    'infolists/text-entry/19' => Infolist::make([
        // #region infolists/text-entry/19
        TextEntry::make($order->placed_at)->date()->dateStyle(DateStyle::Long),
        // #endregion infolists/text-entry/19
    ]),
    'infolists/text-entry/20' => Infolist::make([
        // #region infolists/text-entry/20
        TextEntry::make($order->placed_at)->time()->timeStyle(DateStyle::Medium),
        // #endregion infolists/text-entry/20
    ]),
    'infolists/text-entry/since' => Infolist::make([
        // #region infolists/text-entry/since
        TextEntry::make($order->placed_at)->since(),
        // #endregion infolists/text-entry/since
    ]),
    'infolists/text-entry/21' => Infolist::make([
        // #region infolists/text-entry/21
        TextEntry::make($order->placed_at)->since()->dateTooltip(),
        // #endregion infolists/text-entry/21
    ]),
    'infolists/text-entry/date-tooltips' => Infolist::make([
        // #region infolists/text-entry/date-tooltips
        TextEntry::make($order->placed_at)->since()->dateTooltip(DateFormat::Date),
        TextEntry::make($order->shipped_at)->date()->dateTooltip(DateFormat::Time),
        TextEntry::make($order->created_at)->dateTime()->dateTooltip(DateFormat::Since),
        // #endregion infolists/text-entry/date-tooltips
    ]),
    'infolists/text-entry/22' => Infolist::make([
        // #region infolists/text-entry/22
        TextEntry::make($order->shipped_at)
            ->label('Shipped, warehouse time')
            ->dateTime()
            ->timezone('America/Chicago'),
        // #endregion infolists/text-entry/22
    ]),
    'infolists/text-entry/phone' => Infolist::make([
        // #region infolists/text-entry/phone
        TextEntry::make($customer->phone)->phone(PhoneFormat::International),
        // #endregion infolists/text-entry/phone
    ]),
    'infolists/text-entry/country-name' => Infolist::make([
        // #region infolists/text-entry/country-name
        TextEntry::make($customer->country)->countryName(),
        // #endregion infolists/text-entry/country-name
    ]),
    'infolists/text-entry/currency-name' => Infolist::make([
        // #region infolists/text-entry/currency-name
        TextEntry::computed('currency', fn (Order $order): string => 'USD')->currencyName(),
        // #endregion infolists/text-entry/currency-name
    ]),
    'infolists/text-entry/language-and-time-zone' => Infolist::make([
        // #region infolists/text-entry/language-and-time-zone
        TextEntry::make($user->locale)->languageName(),
        TextEntry::make($user->timezone)->timeZoneName(),
        // #endregion infolists/text-entry/language-and-time-zone
    ]),
    'infolists/text-entry/6' => Infolist::make([
        // #region infolists/text-entry/6
        TextEntry::make($product->name)->limit(10),
        // #endregion infolists/text-entry/6
    ]),
    'infolists/text-entry/7' => Infolist::make([
        // #region infolists/text-entry/7
        TextEntry::make($product->name)->words(2),
        // #endregion infolists/text-entry/7
    ]),
    'infolists/text-entry/8' => Infolist::make([
        // #region infolists/text-entry/8
        TextEntry::make($order->notes)->lineClamp(1)->columnSpan(1),
        // #endregion infolists/text-entry/8
    ]),
    'infolists/text-entry/without-wrap' => Infolist::make([
        // #region infolists/text-entry/without-wrap
        TextEntry::make($order->notes)->withoutWrap()->columnSpan(1),
        // #endregion infolists/text-entry/without-wrap
    ]),
    'infolists/text-entry/9' => Infolist::make([
        // #region infolists/text-entry/9
        TextEntry::make($product->name)->size(TextSize::Lg)->weight(FontWeight::Semibold),
        // #endregion infolists/text-entry/9
    ]),
    'infolists/text-entry/10' => Infolist::make([
        // #region infolists/text-entry/10
        TextEntry::make($product->sku)
            ->label('SKU')
            ->fontFamily(FontFamily::Mono)
            ->copyable(),
        // #endregion infolists/text-entry/10
    ]),
    'infolists/text-entry/27' => Infolist::make([
        // #region infolists/text-entry/27
        TextEntry::make($customer->tags)->list(),
        // #endregion infolists/text-entry/27
    ]),
    'infolists/text-entry/avatar' => Infolist::make([
        // #region infolists/text-entry/avatar
        TextEntry::make($customer->name)->avatar(),
        // #endregion infolists/text-entry/avatar
    ]),
    'infolists/text-entry/28' => Infolist::make([
        // #region infolists/text-entry/28
        TextEntry::make($customer->tags)->bulleted(),
        // #endregion infolists/text-entry/28
    ]),
    'infolists/text-entry/30' => Infolist::make([
        // #region infolists/text-entry/30
        TextEntry::make($product->keywords)
            ->separator(',')
            ->badge()
            ->placeholder('No keywords'),
        // #endregion infolists/text-entry/30
    ]),
    'infolists/text-entry/limit-list' => Infolist::make([
        // #region infolists/text-entry/limit-list
        TextEntry::make($customer->tags)->limitList(2),
        // #endregion infolists/text-entry/limit-list
    ]),
    'infolists/text-entry/29' => Infolist::make([
        // #region infolists/text-entry/29
        TextEntry::relationship($customer->orders->number)
            ->label('Orders')
            ->badge()
            ->prefix('#')
            ->limitList(5)
            ->expandableLimitedList(),
        // #endregion infolists/text-entry/29
    ]),
    'infolists/text-entry/31' => Infolist::make([
        // #region infolists/text-entry/31
        TextEntry::make($order->notes)->markdown()->columnSpanFull(),
        // #endregion infolists/text-entry/31
    ]),
    'infolists/text-entry/32' => Infolist::make([
        // #region infolists/text-entry/32
        TextEntry::make($product->description)
            ->html()
            ->placeholder('Not written yet')
            ->columnSpanFull(),
        // #endregion infolists/text-entry/32
    ]),
    'infolists/text-entry/attachments' => Infolist::make([
        // #region infolists/text-entry/attachments
        TextEntry::make($product->description)
            ->html()
            ->fileAttachmentsDisk('s3')
            ->fileAttachmentsVisibility(FileVisibility::Public),
        // #endregion infolists/text-entry/attachments
    ]),
    'infolists/text-entry/33' => Infolist::make([
        // #region infolists/text-entry/33
        TextEntry::relationship($product->category->name)->label('Category'),
        // #endregion infolists/text-entry/33
    ]),
    'infolists/text-entry/36' => Infolist::make([
        // #region infolists/text-entry/36
        TextEntry::count($order->items)->label('Order lines'),
        TextEntry::sum($order->items->quantity)->label('Units'),
        TextEntry::avg($order->items->unit_price)->label('Average line price')->money('USD'),
        TextEntry::exists($order->items)->label('Has items'),
        // #endregion infolists/text-entry/36
    ]),
    'infolists/text-entry/35' => Infolist::make([
        // #region infolists/text-entry/35
        TextEntry::computed('margin', fn (Product $product): ?string => $product->cost === null
            ? null
            : bcsub($product->price, $product->cost, 2))
            ->money('USD')
            ->placeholder('No cost set')
            ->visibleFor('viewCost'),
        // #endregion infolists/text-entry/35
    ]),
    'infolists/text-entry/translated' => Infolist::make([
        // #region infolists/text-entry/translated
        TextEntry::make($product->summary)->translatable(),
        // #endregion infolists/text-entry/translated
    ]),
    'infolists/text-entry/26' => Infolist::make([
        // #region infolists/text-entry/26
        TextEntry::make($order->total)->money('EUR')->locale('de-DE'),
        // #endregion infolists/text-entry/26
    ]),
    'infolists/text-entry/peek' => Infolist::make([
        // #region infolists/text-entry/peek
        TextEntry::relationship($order->customer->name)->label('Customer')->peek(),
        // #endregion infolists/text-entry/peek
    ]),
    'infolists/text-entry/peek-with' => Infolist::make([
        // #region infolists/text-entry/peek-with
        TextEntry::relationship($order->customer->name)
            ->label('Customer')
            ->peekUsing(Customer::class, fn (Columns $customer): array => [
                $customer->email,
                $customer->phone,
            ]),
        // #endregion infolists/text-entry/peek-with
    ]),
    'infolists/text-entry/delivery' => Infolist::make([
        TextEntry::make($order->number),
        // #region infolists/text-entry/delivery
        TextEntry::loaded('delivery', Tracking::deliveries(...))->placeholder('Not with the carrier'),
        // #endregion infolists/text-entry/delivery
    ]),
];
