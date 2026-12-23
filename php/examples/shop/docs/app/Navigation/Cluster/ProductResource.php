<?php

declare(strict_types=1);

namespace Docs\Navigation\Cluster;

// #region panels/navigation/clusters-2
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function cluster(): string
    {
        return CatalogCluster::class;
    }

    public function navigationIcon(): Icon
    {
        return Icon::Package;
    }

    public function navigationSort(): int
    {
        return 1;
    }

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            TextInput::make($product->slug)->required()->maxLength(255)->unique(),
            TextInput::make($product->sku)->required()->maxLength(32)->unique(),
            TextInput::make($product->price)->required()->minValue(0),
            Select::relationship($product->category->name)->required(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->sortable()->searchable(),
        ]);
    }
}
// #endregion panels/navigation/clusters-2
