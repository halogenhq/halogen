<?php

declare(strict_types=1);

namespace Docs\Forms\ColorPicker;

// #region forms/slider/color-picker-1
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\ColorPicker;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    protected string $model = Category::class;

    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            ColorPicker::make($category->color)->nullable(),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name),
        ]);
    }
}
// #endregion forms/slider/color-picker-1
