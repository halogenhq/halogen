<?php

declare(strict_types=1);

namespace Docs\Pages\Simple;

// #region resources/pages/simple-resources-1
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\Derive;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    protected string $model = Category::class;

    public function isSimple(): bool
    {
        return true;
    }

    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            TextInput::make($category->name)->required()->maxLength(255),
            TextInput::make($category->slug)
                ->deriveFrom($category->name, Derive::Slug)
                ->required()
                ->maxLength(255)
                ->unique(),
            TreeSelect::relationship($category->parent->name, $category->parent->parent_id)
                ->label('Parent')
                ->nullable()
                ->ignoreRecord(),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name)->sortable()->searchable(),
            TextColumn::make($category->slug),
        ]);
    }
}
// #endregion resources/pages/simple-resources-1
