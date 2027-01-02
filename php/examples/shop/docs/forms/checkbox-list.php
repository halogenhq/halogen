<?php

declare(strict_types=1);

use App\Enums\Newsletter;
use App\Models\Customer;
use App\Models\Product;
use Docs\Forms\CheckboxList\CustomerResource;
use Docs\RelatedValues\Options\TagSlugs;
use Halogen\Eloquent\Columns;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Schema\GridDirection;
use Illuminate\Support\Facades\Auth;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

return [
    'forms/checkbox-list/3' => (new CustomerResource)->form($customer),
    'forms/checkbox-list/4' => Form::make([
        // #region forms/checkbox-list/4
        CheckboxList::enum($customer->newsletters),
        // #endregion forms/checkbox-list/4
    ]),
    'forms/checkbox-list/option-groups' => Form::make([
        // #region forms/checkbox-list/option-groups
        CheckboxList::make($customer->newsletters)->optionGroups([
            'Products' => ['new_arrivals' => 'New arrivals', 'back_in_stock' => 'Back in stock'],
            'Savings' => ['offers' => 'Offers'],
        ]),
        // #endregion forms/checkbox-list/option-groups
    ]),
    'forms/checkbox-list/dependent' => Form::make([
        // #region forms/checkbox-list/dependent
        Select::make($customer->country)->options(['Canada' => 'Canada', 'United States' => 'United States']),
        // The coupons are for orders that ship in the United States.
        CheckboxList::make($customer->newsletters)->optionsUsing(fn (string $country): array => [
            'new_arrivals' => 'New arrivals',
            'back_in_stock' => 'Back in stock',
            ...($country === 'United States' ? ['offers' => 'Offers'] : []),
        ], $customer->country),
        // #endregion forms/checkbox-list/dependent
    ]),
    'forms/checkbox-list/5' => Form::make([
        // #region forms/checkbox-list/5
        CheckboxList::enum($customer->newsletters)->default(Newsletter::NewArrivals, Newsletter::BackInStock),
        // #endregion forms/checkbox-list/5
    ]),
    'forms/checkbox-list/default-with' => Form::make([
        // #region forms/checkbox-list/default-with
        CheckboxList::enum($customer->newsletters)->defaultUsing(
            fn (): array => Auth::user()?->isAdmin() ? [] : [Newsletter::NewArrivals],
        ),
        // #endregion forms/checkbox-list/default-with
    ]),
    'forms/checkbox-list/bulk-toggleable' => Form::make([
        // #region forms/checkbox-list/bulk-toggleable
        CheckboxList::enum($customer->newsletters)->bulkToggleable(),
        // #endregion forms/checkbox-list/bulk-toggleable
    ]),
    'forms/checkbox-list/8' => Form::make([
        // #region forms/checkbox-list/8
        CheckboxList::enum($customer->newsletters)->maxItems(2),
        // #endregion forms/checkbox-list/8
    ]),
    'forms/checkbox-list/min-items' => Form::make([
        // #region forms/checkbox-list/min-items
        CheckboxList::enum($customer->newsletters)->minItems(2),
        // #endregion forms/checkbox-list/min-items
    ]),
    'forms/checkbox-list/max-items-for-processing' => Form::make([
        // #region forms/checkbox-list/max-items-for-processing
        CheckboxList::enum($customer->newsletters)->maxItemsForProcessing(1000),
        // #endregion forms/checkbox-list/max-items-for-processing
    ]),
    'forms/checkbox-list/7' => Form::make([
        // #region forms/checkbox-list/7
        CheckboxList::enum($customer->newsletters)->disabledOptions(Newsletter::BackInStock),
        // #endregion forms/checkbox-list/7
    ]),
    'forms/checkbox-list/6' => Form::make([
        // #region forms/checkbox-list/6
        CheckboxList::enum($customer->newsletters)->descriptions([
            'new_arrivals' => 'The products added to the catalog each week.',
            'offers' => 'Sales and coupons, a few times a month.',
            'back_in_stock' => 'A product the customer looked at is in stock again.',
        ]),
        // #endregion forms/checkbox-list/6
    ]),
    'forms/checkbox-list/cards' => Form::make([
        // #region forms/checkbox-list/cards
        CheckboxList::enum($customer->newsletters)
            ->descriptions(Newsletter::descriptions())
            ->cards()
            ->icons(Newsletter::icons()),
        // #endregion forms/checkbox-list/cards
    ]),
    'forms/checkbox-list/columns' => Form::make([
        // #region forms/checkbox-list/columns
        CheckboxList::enum($customer->newsletters)->columns(2),
        // #endregion forms/checkbox-list/columns
    ]),
    'forms/checkbox-list/9' => Form::make([
        // #region forms/checkbox-list/9
        CheckboxList::enum($customer->newsletters)->columns(['default' => 1, 'md' => 3]),
        // #endregion forms/checkbox-list/9
    ]),
    'forms/checkbox-list/grid-direction' => Form::make([
        // #region forms/checkbox-list/grid-direction
        CheckboxList::enum($customer->newsletters)->columns(2)->gridDirection(GridDirection::Column),
        // #endregion forms/checkbox-list/grid-direction
    ]),
    'forms/checkbox-list/10' => Form::make([
        // #region forms/checkbox-list/10
        CheckboxList::belongsToMany($product->tags->name)->columns(3)->searchable(),
        // #endregion forms/checkbox-list/10
    ]),
    'forms/checkbox-list/related' => Form::make([
        // #region forms/checkbox-list/related
        CheckboxList::related($product->input('tag_slugs'), new TagSlugs)->columns(3)->searchable(),
        // #endregion forms/checkbox-list/related
    ]),
];
