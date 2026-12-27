<?php

declare(strict_types=1);

namespace Docs\Tables\Tree;

use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class MenuCategoryResource extends Resource
{
    protected string $model = Category::class;

    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return (new CategoryResource)->form($category);
    }

    // #region tables/tree/reorder
    public function table(Columns $category): Table
    {
        return Table::make([TextColumn::make($category->name)])
            ->withoutPagination()
            ->defaultSort($category->position)
            ->tree($category->parent)
            ->reorderable($category->position);
    }
    // #endregion tables/tree/reorder
}
