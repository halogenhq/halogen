<?php

declare(strict_types=1);

namespace Docs\Authorization\Named;

// #region users-and-access/authorization/named-ability
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required(),
            TextInput::make($product->cost)
                ->prefix('$')
                ->minValue(0)
                ->visibleFor('viewCost'),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }
}
// #endregion users-and-access/authorization/named-ability
