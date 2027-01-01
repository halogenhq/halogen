<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Models\Supplier;
use App\Models\User;
use Docs\Forms\TextInput\CustomerResource;
use Docs\Models\Address;
use Docs\Models\GatewaySettings;
use Docs\Models\Gift;
use Docs\Models\Listing;
use Docs\Models\Newsletter;
use Docs\Models\Quote;
use Docs\Models\Refund;
use Docs\Models\Shipment;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Schema\Autocapitalize;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\Derive;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Illuminate\Support\Facades\Auth;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);
$order = new Columns(Order::class);
$user = new Columns(User::class);
$supplier = new Columns(Supplier::class);
$address = new Columns(Address::class);
$gift = new Columns(Gift::class);
$quote = new Columns(Quote::class);
$refund = new Columns(Refund::class);
$gateway = new Columns(GatewaySettings::class);
$listing = new Columns(Listing::class);
$shipment = new Columns(Shipment::class);
$newsletter = new Columns(Newsletter::class);

return [
    'forms/text-input/1' => (new CustomerResource)->form($customer),
    'forms/text-input/3' => Form::make([
        // #region forms/text-input/3
        TextInput::make($customer->email)->email()->required()->unique(),
        // #endregion forms/text-input/3
    ]),
    'forms/text-input/4' => Form::make([
        // #region forms/text-input/4
        TextInput::make($customer->phone)->tel()->nullable()->maxLength(32),
        // #endregion forms/text-input/4
    ]),
    'forms/text-input/5' => Form::make([
        // #region forms/text-input/5
        TextInput::make($supplier->website)->url()->nullable()->maxLength(255),
        // #endregion forms/text-input/5
    ]),
    'forms/text-input/9' => Form::make([
        // #region forms/text-input/9
        TextInput::make($shipment->weight_kg)->numeric(),
        // #endregion forms/text-input/9
    ]),
    'forms/text-input/10' => Form::make([
        // #region forms/text-input/10
        TextInput::make($address->postal_code)->integer()->length(5),
        // #endregion forms/text-input/10
    ]),
    'forms/text-input/11' => Form::make([
        // #region forms/text-input/11
        TextInput::make($product->stock)->minValue(0)->suffix('units')->required(),
        // #endregion forms/text-input/11
    ]),
    'forms/text-input/12' => Form::make([
        // #region forms/text-input/12
        TextInput::make($product->price)->prefix('$')->minValue(0)->maxValue(10_000)->required(),
        // #endregion forms/text-input/12
    ]),
    'forms/text-input/13' => Form::make([
        // #region forms/text-input/13
        TextInput::make($product->stock)->step(6)->required(),
        // #endregion forms/text-input/13
    ]),
    'forms/text-input/14' => Form::make([
        // #region forms/text-input/14
        TextInput::make($product->stock)->minValue(0)->multipleOf(6)->required(),
        // #endregion forms/text-input/14
    ]),
    'forms/text-input/15' => Form::make([
        // #region forms/text-input/15
        TextInput::make($product->sale_price)->nullable(),
        TextInput::make($product->price)->gt($product->sale_price)->required(),
        // #endregion forms/text-input/15
    ]),
    'forms/text-input/16' => Form::make([
        // #region forms/text-input/16
        TextInput::make($product->price)->required(),
        TextInput::make($product->sale_price)->nullable()->lt($product->price),
        // #endregion forms/text-input/16
    ]),
    'forms/text-input/inclusive' => Form::make([
        // #region forms/text-input/inclusive
        TextInput::make($product->price)->gte($product->sale_price)->required(),
        TextInput::make($product->sale_price)->nullable()->lte($product->price),
        // #endregion forms/text-input/inclusive
    ]),
    'forms/text-input/24' => Form::make([
        // #region forms/text-input/24
        TextInput::make($product->price)->money('USD')->minValue(0)->required(),
        // #endregion forms/text-input/24
    ]),
    'forms/text-input/25' => Form::make([
        // #region forms/text-input/25
        TextInput::make($quote->amount)->required()->suffix('VND')->moneyMask(precision: 0),
        // #endregion forms/text-input/25
    ]),
    'forms/text-input/minor-units' => Form::make([
        // #region forms/text-input/minor-units
        TextInput::make($refund->amount)->money('USD')->minorUnits()->minValue(50)->required(),
        // #endregion forms/text-input/minor-units
    ]),
    'forms/text-input/money-from' => Form::make([
        // #region forms/text-input/money-from
        Select::currency($refund->currency)->only('EUR', 'JPY', 'USD')->required(),
        TextInput::make($refund->amount)->money('USD')->moneyFrom($refund->currency)->minorUnits()->required(),
        // #endregion forms/text-input/money-from
    ]),
    'forms/text-input/pattern' => Form::make([
        // #region forms/text-input/pattern
        TextInput::make($product->sku)->label('SKU')->mask('aaa-9999'),
        // #endregion forms/text-input/pattern
    ]),
    'forms/text-input/6' => Form::make([
        // #region forms/text-input/6
        TextInput::make($user->password)
            ->password()
            ->requiredOn(Operation::Create)
            ->minLength(12),
        // #endregion forms/text-input/6
    ]),
    'forms/text-input/7' => Form::make([
        // #region forms/text-input/7
        TextInput::make($user->input('password'))->password()->revealable(),
        // #endregion forms/text-input/7
    ]),
    'forms/text-input/8' => Form::make([
        // #region forms/text-input/8
        TextInput::make($user->input('current_password'))->password()->currentPassword()->required(),
        // #endregion forms/text-input/8
    ]),
    'forms/text-input/17' => Form::make([
        // #region forms/text-input/17
        TextInput::make($order->number)->prefix('#'),
        // #endregion forms/text-input/17
    ]),
    'forms/text-input/18' => Form::make([
        // #region forms/text-input/18
        TextInput::make($product->stock)->suffix('units')->required(),
        // #endregion forms/text-input/18
    ]),
    'forms/text-input/19' => Form::make([
        // #region forms/text-input/19
        TextInput::make($customer->email)->email()->prefixIcon(Icon::Mail),
        // #endregion forms/text-input/19
    ]),
    'forms/text-input/20' => Form::make([
        // #region forms/text-input/20
        TextInput::make($customer->country)->suffixIcon(Icon::Globe),
        // #endregion forms/text-input/20
    ]),
    'forms/text-input/21' => Form::make([
        // #region forms/text-input/21
        TextInput::make($customer->phone)->tel()->nullable()->copyable(),
        // #endregion forms/text-input/21
    ]),
    'forms/text-input/merge-tags' => Form::make([
        // #region forms/text-input/merge-tags
        TextInput::make($newsletter->subject)
            ->required()
            ->mergeTags(['first_name' => 'First name', 'country' => 'Country']),
        // #endregion forms/text-input/merge-tags
    ]),
    'forms/text-input/26' => Form::make([
        // #region forms/text-input/26
        TextInput::make($customer->country)->datalist('United States', 'Canada', 'Mexico'),
        // #endregion forms/text-input/26
    ]),
    'forms/text-input/27' => Form::make([
        // #region forms/text-input/27
        TextInput::make($customer->name)->autocapitalize(Autocapitalize::Words),
        // #endregion forms/text-input/27
    ]),
    'forms/text-input/28' => Form::make([
        // #region forms/text-input/28
        TextInput::make($customer->country)->autocomplete(Autocomplete::CountryName),
        // #endregion forms/text-input/28
    ]),
    'forms/text-input/30' => Form::make([
        // #region forms/text-input/30
        TextInput::make($gift->engraving)->withoutTrim(),
        // #endregion forms/text-input/30
    ]),
    'forms/text-input/31' => Form::make([
        // #region forms/text-input/31
        TextInput::make($customer->phone)->tel()->nullable()->stripCharacters('(', ')', '-', ' '),
        // #endregion forms/text-input/31
    ]),
    'forms/text-input/32' => Form::make([
        // #region forms/text-input/32
        TextInput::make($product->name),
        TextInput::make($product->slug)->deriveFrom($product->name, Derive::Slug)->required()->unique(),
        // #endregion forms/text-input/32
    ]),
    'forms/text-input/33' => Form::make([
        // #region forms/text-input/33
        TextInput::make($listing->brand),
        TextInput::make($listing->name),
        TextInput::make($listing->title)->deriveFromTemplate('{} {}', $listing->brand, $listing->name),
        // #endregion forms/text-input/33
    ]),
    'forms/text-input/34' => Form::make([
        // #region forms/text-input/34
        TextInput::make($customer->country)->default('United States'),
        // #endregion forms/text-input/34
    ]),
    'forms/text-input/35' => Form::make([
        // #region forms/text-input/35
        TextInput::make($order->notes)->nullable()->defaultUsing(fn (): string => 'Taken by '.Auth::user()?->name),
        // #endregion forms/text-input/35
    ]),
    'forms/text-input/29' => Form::make([
        // #region forms/text-input/29
        TextInput::make($customer->name)->required()->trim(),
        // #endregion forms/text-input/29
    ]),
    'forms/text-input/payment-gateway-key' => Form::make([
        // #region forms/text-input/payment-gateway-key
        TextInput::make($gateway->payment_gateway_key)
            ->password()
            ->nullable()
            ->helperText('Leave it blank to keep the current key.'),
        // #endregion forms/text-input/payment-gateway-key
    ]),
];
