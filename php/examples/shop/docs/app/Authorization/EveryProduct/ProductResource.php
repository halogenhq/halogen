<?php

declare(strict_types=1);

namespace Docs\Authorization\EveryProduct;

use App\Models\Product;
use App\Models\Scopes\ActiveScope;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([TextInput::make($product->name)->required()]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)]);
    }

    // #region users-and-access/authorization/scoping-1
    public function query(Builder $query): Builder
    {
        return $query->withoutGlobalScope(ActiveScope::class);
    }
    // #endregion users-and-access/authorization/scoping-1
}
