<?php

declare(strict_types=1);

namespace Docs\Tables\ClientSide;

// #region tables/custom-data/client-side-1
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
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
        return Form::make([TextInput::make($category->name)->required()]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name)->sortable()->searchable(),
            TextColumn::count($category->products)->label('Products')->sortable(),
        ])->clientSide();
    }
}
// #endregion tables/custom-data/client-side-1
