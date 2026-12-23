<?php

declare(strict_types=1);

namespace Docs\GlobalSearch\Links;

use App\Models\Customer;
use Docs\GlobalSearch\OrderResource;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    protected string $model = Customer::class;

    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    // #region resources/global-search/6
    public function globalSearch(Columns $customer): GlobalSearch
    {
        return GlobalSearch::make([$customer->name, $customer->email])
            ->actions([
                UrlAction::make('Email')->urlUsing(fn (Customer $customer): string => "mailto:{$customer->email}"),
                UrlAction::make('Orders')
                    ->urlUsing(fn (Customer $customer): string => OrderResource::indexUrl(['filter' => ['customer' => $customer->id]]))
                    ->openUrlInNewTab(),
            ]);
    }
    // #endregion resources/global-search/6

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->searchable(),
        ]);
    }
}
