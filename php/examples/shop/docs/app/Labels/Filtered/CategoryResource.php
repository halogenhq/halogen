<?php

declare(strict_types=1);

namespace Docs\Labels\Filtered;

use App\Admin\ProductResource;
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Widgets\ListUrl;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([TextInput::make($category->name)->required()]);
    }

    // #region resources/labels-and-urls/filtered-list
    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name)->sortable()->searchable(),
            TextColumn::count($category->products)
                ->label('Products')
                ->urlUsing(fn (Category $category): string => (string) ListUrl::to(ProductResource::class)->filter('category', $category->id)),
        ]);
    }
    // #endregion resources/labels-and-urls/filtered-list
}
