<?php

declare(strict_types=1);

use App\Enums\Newsletter;
use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Models\User;
use Docs\Forms\Select\Address;
use Docs\Forms\Select\OrderResource;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Repeater;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Schema\Icon;
use Halogen\Schema\SelectPosition;
use Illuminate\Support\Facades\Auth;

use function Halogen\Form\outerField;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);
$order = new Columns(Order::class);
$user = new Columns(User::class);
$countries = [
    'Canada' => 'Canada',
    'United States' => 'United States',
];

return [
    'forms/select/3' => (new OrderResource)->form($order),
    'forms/select/4' => Form::make([
        // #region forms/select/4
        Select::enum($order->status),
        // #endregion forms/select/4
    ]),
    'forms/select/5' => Form::make([
        // #region forms/select/5
        Select::make($customer->country)->optionGroups([
            'North America' => ['Canada' => 'Canada', 'United States' => 'United States'],
            'Europe' => ['France' => 'France', 'Germany' => 'Germany'],
        ]),
        // #endregion forms/select/5
    ]),
    'forms/select/6' => Form::make([
        // #region forms/select/6
        Select::boolean($product->featured),
        // #endregion forms/select/6
    ]),
    'forms/select/country' => Form::make([
        // #region forms/select/country
        Select::country($customer->country)->required(),
        // #endregion forms/select/country
    ]),
    'forms/select/time-zone' => Form::make([
        // #region forms/select/time-zone
        Select::timeZone($user->timezone)->nullable(),
        // #endregion forms/select/time-zone
    ]),
    'forms/select/preferred' => Form::make([
        // #region forms/select/preferred
        Select::country($customer->country)->preferred('US', 'GB'),
        // #endregion forms/select/preferred
    ]),
    'forms/select/only' => Form::make([
        // #region forms/select/only
        Select::language($user->locale)->nullable()->only('en', 'es'),
        // #endregion forms/select/only
    ]),
    'forms/select/14' => Form::make([
        // #region forms/select/14
        Select::make($customer->country)->options($countries)->searchable(),
        // #endregion forms/select/14
    ]),
    'forms/select/7' => Form::make([
        // #region forms/select/7
        Select::make($order->shipping_country)
            ->searchResultsUsing(fn (string $search): array => Customer::query()
                ->whereLike('country', "%{$search}%")
                ->distinct()
                ->limit(50)
                ->get(['country'])
                ->mapWithKeys(fn (Customer $customer): array => [$customer->country => $customer->country])
                ->all())
            ->optionLabelsUsing(fn (array $countries): array => array_combine($countries, $countries)),
        // #endregion forms/select/7
    ]),
    'forms/select/15' => Form::make([
        // #region forms/select/15
        Select::relationship($order->customer->name)->searchDebounce(500)->required(),
        // #endregion forms/select/15
    ]),
    'forms/select/dependent' => Form::make([
        // #region forms/select/dependent
        Select::make($customer->country)->options(['Canada' => 'Canada', 'United States' => 'United States']),
        Select::make($customer->region)
            ->nullable()
            ->optionsUsing(fn (string $country): array => match ($country) {
                'Canada' => ['ON' => 'Ontario', 'QC' => 'Quebec'],
                'United States' => ['CA' => 'California', 'NY' => 'New York', 'TX' => 'Texas'],
                default => [],
            }, $customer->country),
        // #endregion forms/select/dependent
    ]),
    'forms/select/dependent-fields' => Form::make([
        TextInput::make($order->shipping_country)->required(),
        Toggle::make($order->gift_wrap),
        // #region forms/select/dependent-fields
        Select::make($order->shipping_method)->optionsUsing(fn (string $country, string $giftWrap): array => [
            'standard' => 'Standard',
            ...($giftWrap === 'true' ? [] : ['express' => 'Express']),
            ...($country === 'United States' ? ['pickup' => 'Pickup'] : []),
        ], $order->shipping_country, $order->gift_wrap),
        // #endregion forms/select/dependent-fields
    ]),
    'forms/select/dependent-outer-field' => Form::make([
        // #region forms/select/dependent-outer-field
        Select::make($customer->country)->options(['Canada' => 'Canada', 'United States' => 'United States']),
        Repeater::make($customer->addresses, Address::class, fn (Columns $address): array => [
            Select::make($address->city)->optionsUsing(fn (string $country): array => match ($country) {
                'Canada' => ['Montreal' => 'Montreal', 'Toronto' => 'Toronto'],
                'United States' => ['Austin' => 'Austin', 'New York' => 'New York'],
                default => [],
            }, outerField($customer->country)),
        ]),
        // #endregion forms/select/dependent-outer-field
    ]),
    'forms/select/11' => Form::make([
        // #region forms/select/11
        Select::enum($customer->newsletters)->nullable()->multiple(),
        // #endregion forms/select/11
    ]),
    'forms/select/12' => Form::make([
        // #region forms/select/12
        Select::enum($customer->newsletters)->nullable()->multiple()->minItems(1)->maxItems(2),
        // #endregion forms/select/12
    ]),
    'forms/select/13' => Form::make([
        // #region forms/select/13
        // The customer's welcome email leads with the first newsletter.
        Select::enum($customer->newsletters)->nullable()->multiple()->reorderable(),
        // #endregion forms/select/13
    ]),
    'forms/select/max-items-for-processing' => Form::make([
        // #region forms/select/max-items-for-processing
        Select::enum($customer->newsletters)->nullable()->multiple()->maxItemsForProcessing(20),
        // #endregion forms/select/max-items-for-processing
    ]),
    'forms/select/9' => Form::make([
        // #region forms/select/9
        Select::enum($customer->newsletters)->nullable()->multiple()->default(Newsletter::NewArrivals),
        // #endregion forms/select/9
    ]),
    'forms/select/10' => Form::make([
        // #region forms/select/10
        // Admins enter the orders that a customer pays by invoice, already paid.
        Select::enum($order->status)->defaultUsing(
            fn (): OrderStatus => Auth::user()?->isAdmin() ? OrderStatus::Processing : OrderStatus::Pending,
        ),
        // #endregion forms/select/10
    ]),
    'forms/select/18' => Form::make([
        // #region forms/select/18
        // The carrier's tracking marks an order delivered, never the team.
        Select::enum($order->status)->disabledOptionsUsing(fn (string $status): bool => $status === 'delivered'),
        // #endregion forms/select/18
    ]),
    'forms/select/16' => Form::make([
        // #region forms/select/16
        Select::enum($customer->newsletters)->nullable()->multiple()->descriptions(Newsletter::descriptions()),
        // #endregion forms/select/16
    ]),
    'forms/select/17' => Form::make([
        // #region forms/select/17
        Select::enum($order->status)->icons(OrderStatus::icons()),
        // #endregion forms/select/17
    ]),
    'forms/select/20' => Form::make([
        // #region forms/select/20
        Select::make($customer->country)->options($countries)->position(SelectPosition::Top),
        // #endregion forms/select/20
    ]),
    'forms/select/placeholder' => Form::make([
        // #region forms/select/placeholder
        Select::make($customer->region)
            ->nullable()
            ->options(['CA' => 'California', 'NY' => 'New York', 'TX' => 'Texas'])
            ->placeholder('Choose a state')
            ->withoutSelectablePlaceholder(),
        // #endregion forms/select/placeholder
    ]),
    'forms/select/empty-message' => Form::make([
        TextInput::make($customer->country)->required(),
        // #region forms/select/empty-message
        Select::make($customer->region)
            ->nullable()
            ->optionsUsing(fn (string $country): array => match ($country) {
                'Canada' => ['ON' => 'Ontario', 'QC' => 'Quebec'],
                'United States' => ['CA' => 'California', 'NY' => 'New York', 'TX' => 'Texas'],
                default => [],
            }, $customer->country)
            ->emptyMessage('Addresses in this country have no region.'),
        // #endregion forms/select/empty-message
    ]),
    'forms/select/19' => Form::make([
        // #region forms/select/19
        Select::relationship($order->customer->name)
            ->required()
            ->emptyMessage('No customer by that name. Add them from Customers first.'),
        // #endregion forms/select/19
    ]),
    'forms/select/22' => Form::make([
        // #region forms/select/22
        Select::make($customer->discount)->options([0 => '0', 5 => '5', 10 => '10', 15 => '15'])->suffix('% off'),
        // #endregion forms/select/22
    ]),
    'forms/select/23' => Form::make([
        // #region forms/select/23
        Select::enum($order->status)->prefixIcon(Icon::Truck),
        // #endregion forms/select/23
    ]),
    'forms/select/distinct-sibling-options' => Form::make([
        // #region forms/select/distinct-sibling-options
        Repeater::make($customer->addresses, Address::class, fn (Columns $address): array => [
            Select::make($address->label)
                ->options(['home' => 'Home', 'work' => 'Work', 'warehouse' => 'Warehouse'])
                ->distinctSiblingOptions()
                ->required(),
        ]),
        // #endregion forms/select/distinct-sibling-options
    ]),
];
