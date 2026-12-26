<?php

declare(strict_types=1);

use App\Admin\Actions\MarkAsShipped;
use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Models\User;
use Docs\Tables\TextColumn\OrderResource;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\DateFormat;
use Halogen\Schema\DateStyle;
use Halogen\Schema\FontFamily;
use Halogen\Schema\FontWeight;
use Halogen\Schema\Icon;
use Halogen\Schema\TextSize;
use Halogen\Table\Collation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);
$customer = new Columns(Customer::class);
$product = new Columns(Product::class);
$user = new Columns(User::class);

// #region tables/text-column/32
$shippable = Table::make([
    TextColumn::make($order->status)->badge()->action(MarkAsShipped::class),
])->recordActions([MarkAsShipped::class]);
// #endregion tables/text-column/32

return [
    'tables/text-column/32' => $shippable,
    'tables/text-column/1' => (new OrderResource)->table($order),
    'tables/text-column/10' => Table::make([
        // #region tables/text-column/10
        TextColumn::make($order->number)->prefix('#'),
        // #endregion tables/text-column/10
    ]),
    'tables/text-column/11' => Table::make([
        // #region tables/text-column/11
        TextColumn::make($product->name),
        TextColumn::make($product->stock)->numeric(0)->suffix(' units'),
        // #endregion tables/text-column/11
    ]),
    'tables/text-column/12' => Table::make([
        // #region tables/text-column/12
        TextColumn::make($order->shipped_at)->dateTime()->placeholder('Not shipped'),
        // #endregion tables/text-column/12
    ]),
    'tables/text-column/13' => Table::make([
        // #region tables/text-column/13
        TextColumn::make($customer->phone)->default('Not given'),
        // #endregion tables/text-column/13
    ]),
    'tables/text-column/24' => Table::make([
        // #region tables/text-column/24
        TextColumn::make($product->status)->badge(),
        // #endregion tables/text-column/24
    ]),
    'tables/text-column/25' => Table::make([
        // #region tables/text-column/25
        TextColumn::make($customer->country)->badge()->color(Color::Info),
        // #endregion tables/text-column/25
    ]),
    'tables/text-column/26' => Table::make([
        // #region tables/text-column/26
        TextColumn::enum($order->status)
            ->badge()
            ->colors(OrderStatus::colors()),
        // #endregion tables/text-column/26
    ]),
    'tables/text-column/avatar' => Table::make([
        // #region tables/text-column/avatar
        TextColumn::make($customer->name)->avatar(),
        // #endregion tables/text-column/avatar
    ]),
    'tables/text-column/21' => Table::make([
        // #region tables/text-column/21
        TextColumn::make($order->shipping_country)->icon(Icon::MapPin),
        // #endregion tables/text-column/21
    ]),
    'tables/text-column/text-formatting-13' => Table::make([
        TextColumn::make($product->name),
        // #region tables/text-column/text-formatting-13
        TextColumn::make($product->stock)->numeric(0),
        // #endregion tables/text-column/text-formatting-13
    ]),
    'tables/text-column/text-formatting-14' => Table::make([
        TextColumn::make($product->name),
        // #region tables/text-column/text-formatting-14
        TextColumn::make($product->price)->money('USD'),
        // #endregion tables/text-column/text-formatting-14
    ]),
    'tables/text-column/text-formatting-2' => Table::make([
        // #region tables/text-column/text-formatting-2
        TextColumn::make($customer->created_at)->label('Customer since')->date(),
        // #endregion tables/text-column/text-formatting-2
    ]),
    'tables/text-column/text-formatting-3' => Table::make([
        // #region tables/text-column/text-formatting-3
        TextColumn::make($order->placed_at)->dateTime(),
        // #endregion tables/text-column/text-formatting-3
    ]),
    'tables/text-column/text-formatting-5' => Table::make([
        // #region tables/text-column/text-formatting-5
        TextColumn::make($order->placed_at)->since(),
        // #endregion tables/text-column/text-formatting-5
    ]),
    'tables/text-column/text-formatting-phone' => Table::make([
        // #region tables/text-column/text-formatting-phone
        TextColumn::make($customer->phone)->phone(),
        // #endregion tables/text-column/text-formatting-phone
    ]),
    'tables/text-column/text-formatting-country-name' => Table::make([
        // #region tables/text-column/text-formatting-country-name
        TextColumn::make($customer->country)->countryName(),
        // #endregion tables/text-column/text-formatting-country-name
    ]),
    'tables/text-column/14' => Table::make([
        // #region tables/text-column/14
        TextColumn::make($order->notes)->limit(60),
        // #endregion tables/text-column/14
    ]),
    'tables/text-column/16' => Table::make([
        // #region tables/text-column/16
        TextColumn::make($order->notes)->wrap(),
        // #endregion tables/text-column/16
    ]),
    'tables/text-column/17' => Table::make([
        // #region tables/text-column/17
        TextColumn::make($order->notes)->lineClamp(2),
        // #endregion tables/text-column/17
    ]),
    'tables/text-column/5' => Table::make([
        // #region tables/text-column/5
        TextColumn::make($customer->name)->searchable(),
        // #endregion tables/text-column/5
    ]),
    'tables/text-column/23' => Table::make([
        // #region tables/text-column/23
        TextColumn::make($order->total)->money('USD')->tooltip('Shipping included'),
        // #endregion tables/text-column/23
    ]),
    'tables/text-column/22' => Table::make([
        // #region tables/text-column/22
        TextColumn::make($product->sku)->copyable(),
        // #endregion tables/text-column/22
    ]),
    'tables/text-column/9' => Table::make([
        // #region tables/text-column/9
        TextColumn::make($order->number)->description($order->shipping_country),
        // #endregion tables/text-column/9
    ]),
    'tables/text-column/27' => Table::make([
        // #region tables/text-column/27
        TextColumn::make($product->featured)->labels([true => 'Featured', false => 'Not featured']),
        // #endregion tables/text-column/27
    ]),
    'tables/text-column/text-formatting-4' => Table::make([
        // #region tables/text-column/text-formatting-4
        TextColumn::make($order->placed_at)->time(),
        // #endregion tables/text-column/text-formatting-4
    ]),
    'tables/text-column/text-formatting-6' => Table::make([
        // #region tables/text-column/text-formatting-6
        TextColumn::make($order->placed_at)->date()->dateStyle(DateStyle::Long),
        // #endregion tables/text-column/text-formatting-6
    ]),
    'tables/text-column/text-formatting-7' => Table::make([
        // #region tables/text-column/text-formatting-7
        TextColumn::make($order->placed_at)->dateTime()->timeStyle(DateStyle::Medium),
        // #endregion tables/text-column/text-formatting-7
    ]),
    'tables/text-column/text-formatting-8' => Table::make([
        // #region tables/text-column/text-formatting-8
        TextColumn::make($order->placed_at)->since()->dateTooltip(DateFormat::Date),
        // #endregion tables/text-column/text-formatting-8
    ]),
    'tables/text-column/text-formatting-9' => Table::make([
        // #region tables/text-column/text-formatting-9
        TextColumn::make($order->placed_at)->since()->dateTooltip(),
        // #endregion tables/text-column/text-formatting-9
    ]),
    'tables/text-column/text-formatting-10' => Table::make([
        // #region tables/text-column/text-formatting-10
        TextColumn::make($order->placed_at)->date()->dateTooltip(DateFormat::Time),
        // #endregion tables/text-column/text-formatting-10
    ]),
    'tables/text-column/text-formatting-11' => Table::make([
        // #region tables/text-column/text-formatting-11
        TextColumn::make($order->placed_at)->dateTime()->dateTooltip(DateFormat::Since),
        // #endregion tables/text-column/text-formatting-11
    ]),
    'tables/text-column/text-formatting-12' => Table::make([
        // #region tables/text-column/text-formatting-12
        TextColumn::make($order->shipped_at)->dateTime()->timezone('Europe/Berlin'),
        // #endregion tables/text-column/text-formatting-12
    ]),
    'tables/text-column/text-formatting-currency' => Table::make([
        // #region tables/text-column/text-formatting-currency
        TextColumn::computed('currency', fn (Order $order): string => 'USD')->currencyName(),
        // #endregion tables/text-column/text-formatting-currency
    ]),
    'tables/text-column/text-formatting-team' => Table::make([
        // #region tables/text-column/text-formatting-team
        TextColumn::make($user->locale)->languageName(),
        TextColumn::make($user->timezone)->timeZoneName(),
        // #endregion tables/text-column/text-formatting-team
    ]),
    'tables/text-column/15' => Table::make([
        // #region tables/text-column/15
        TextColumn::make($order->notes)->words(12),
        // #endregion tables/text-column/15
    ]),
    'tables/text-column/18' => Table::make([
        // #region tables/text-column/18
        TextColumn::make($product->sku)->size(TextSize::Xs),
        // #endregion tables/text-column/18
    ]),
    'tables/text-column/19' => Table::make([
        // #region tables/text-column/19
        TextColumn::make($product->name)->weight(FontWeight::Semibold),
        // #endregion tables/text-column/19
    ]),
    'tables/text-column/20' => Table::make([
        // #region tables/text-column/20
        TextColumn::make($product->sku)->fontFamily(FontFamily::Mono),
        // #endregion tables/text-column/20
    ]),
    'tables/text-column/text-formatting-18' => Table::make([
        // #region tables/text-column/text-formatting-18
        TextColumn::make($product->images)->label('Files')->list(),
        // #endregion tables/text-column/text-formatting-18
    ]),
    'tables/text-column/text-formatting-19' => Table::make([
        // #region tables/text-column/text-formatting-19
        TextColumn::make($product->images)->label('Files')->bulleted(),
        // #endregion tables/text-column/text-formatting-19
    ]),
    'tables/text-column/text-formatting-22' => Table::make([
        // #region tables/text-column/text-formatting-22
        TextColumn::make($order->notes)->separator(';')->badge(),
        // #endregion tables/text-column/text-formatting-22
    ]),
    'tables/text-column/text-formatting-20' => Table::make([
        // #region tables/text-column/text-formatting-20
        TextColumn::make($product->images)->label('Files')->list()->limitList(2),
        // #endregion tables/text-column/text-formatting-20
    ]),
    'tables/text-column/text-formatting-21' => Table::make([
        // #region tables/text-column/text-formatting-21
        TextColumn::make($product->images)->list()->limitList(2)->expandableLimitedList(),
        // #endregion tables/text-column/text-formatting-21
    ]),
    'tables/text-column/translated' => Table::make([
        // #region tables/text-column/translated
        TextColumn::make($product->summary)->translatable(),
        // #endregion tables/text-column/translated
    ]),
    'tables/text-column/text-formatting-16' => Table::make([
        TextColumn::make($order->number),
        // #region tables/text-column/text-formatting-16
        TextColumn::make($order->total)->money('EUR')->locale('de-DE'),
        // #endregion tables/text-column/text-formatting-16
    ]),
    'tables/text-column/text-formatting-money-with' => Table::make([
        TextColumn::make($order->number),
        // #region tables/text-column/text-formatting-money-with
        TextColumn::make($order->total)->moneyUsing(fn (Order $order): string => match ($order->shipping_country) {
            'United Kingdom' => 'GBP',
            'France' => 'EUR',
            default => 'USD',
        }),
        // #endregion tables/text-column/text-formatting-money-with
    ]),
    'tables/text-column/text-formatting-15' => Table::make([
        TextColumn::make($product->name),
        // #region tables/text-column/text-formatting-15
        TextColumn::make($product->stock)->numeric(1)->divideBy(12)->suffix(' dozen'),
        // #endregion tables/text-column/text-formatting-15
    ]),
    'tables/text-column/text-formatting-17' => Table::make([
        TextColumn::make($product->name),
        // #region tables/text-column/text-formatting-17
        TextColumn::make($product->stock)->numeric(0)->compact(),
        // #endregion tables/text-column/text-formatting-17
    ]),
    'tables/text-column/text-formatting-23' => Table::make([
        // #region tables/text-column/text-formatting-23
        TextColumn::make($order->notes)->markdown()->lineClamp(2),
        // #endregion tables/text-column/text-formatting-23
    ]),
    'tables/text-column/text-formatting-24' => Table::make([
        // #region tables/text-column/text-formatting-24
        TextColumn::make($product->description)->html()->lineClamp(3),
        // #endregion tables/text-column/text-formatting-24
    ]),
    'tables/text-column/28' => Table::make([
        // #region tables/text-column/28
        TextColumn::make($order->number)
            ->descriptionUsing(fn (Order $order): ?string => $order->shipped_at === null ? null : "Shipped to {$order->shipping_country}"),
        // #endregion tables/text-column/28
    ]),
    'tables/text-column/30' => Table::make([
        // #region tables/text-column/30
        TextColumn::make($product->name),
        TextColumn::make($product->stock)->numeric(0)->colorUsing(fn (Product $product): ?Color => match (true) {
            $product->stock === 0 => Color::Danger,
            $product->stock < 10 => Color::Warning,
            default => null,
        }),
        // #endregion tables/text-column/30
    ]),
    'tables/text-column/31' => Table::make([
        // #region tables/text-column/31
        TextColumn::enum($order->status)->badge()->icons(OrderStatus::icons()),
        // #endregion tables/text-column/31
    ]),
    'tables/text-column/icon-of-record' => Table::make([
        // #region tables/text-column/icon-of-record
        TextColumn::make($order->number)
            ->iconUsing(fn (Order $order): ?Icon => $order->status->isOpen() && $order->notes !== null ? Icon::MessageSquare : null),
        // #endregion tables/text-column/icon-of-record
    ]),
    'tables/text-column/text-formatting-1' => Table::make([
        // #region tables/text-column/text-formatting-1
        TextColumn::make($product->name),
        TextColumn::make($product->price)->money('USD')->numeric(0),
        // #endregion tables/text-column/text-formatting-1
    ]),
    'tables/text-column/29' => Table::make([
        // #region tables/text-column/29
        TextColumn::make($order->number)->tooltipUsing(fn (Order $order): ?string => $order->notes),
        // #endregion tables/text-column/29
    ]),
    'tables/text-column/33' => Table::make([
        // #region tables/text-column/33
        TextColumn::make($product->sku)->withoutClick(),
        // #endregion tables/text-column/33
    ]),
    'tables/text-column/7' => Table::make([
        // #region tables/text-column/7
        TextColumn::make($customer->email)->searchableIndividually(),
        // #endregion tables/text-column/7
    ]),
    'tables/text-column/8' => Table::make([
        // #region tables/text-column/8
        TextColumn::make($customer->phone)->searchableIndividually()->withoutListSearch(),
        // #endregion tables/text-column/8
    ]),
    'tables/text-column/6' => Table::make([
        // #region tables/text-column/6
        TextColumn::make($product->sku)->searchable()->withoutSearchFolding(),
        // #endregion tables/text-column/6
    ]),
    'tables/text-column/4' => Table::make([
        // #region tables/text-column/4
        TextColumn::make($product->sku)->sortable()->sortCollation(Collation::Binary),
        // #endregion tables/text-column/4
    ]),
];
