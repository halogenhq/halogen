<?php

declare(strict_types=1);

namespace Docs\Navigation\Order;

// #region resources/labels-and-urls/3
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    protected string $model = Category::class;

    public function navigationIcon(): Icon
    {
        return Icon::FolderTree;
    }

    public function navigationActiveIcon(): Icon
    {
        return Icon::FolderOpen;
    }

    public function navigationGroup(): string
    {
        return 'Catalog';
    }

    public function navigationParentItem(): string
    {
        return ProductResource::class;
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
            TextInput::make($category->slug)->required()->maxLength(255)->unique(),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name),
        ]);
    }
}
// #endregion resources/labels-and-urls/3
