<?php

declare(strict_types=1);

namespace Docs\Tutorial\Catalog;

// #region getting-started/tutorial/products-10
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\Derive;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
class CategoryResource extends Resource
{
    protected string $model = Category::class;

    public function isSimple(): bool
    {
        return true;
    }

    public function navigationIcon(): Icon
    {
        return Icon::FolderTree;
    }

    public function navigationGroup(): string
    {
        return 'Catalog';
    }

    public function navigationSort(): int
    {
        return 2;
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
            TextColumn::relationship($category->parent->name)->label('Parent')->placeholder('Top level'),
            TextColumn::count($category->products)->label('Products')->sortable(),
        ]);
    }
}
// #endregion getting-started/tutorial/products-10
