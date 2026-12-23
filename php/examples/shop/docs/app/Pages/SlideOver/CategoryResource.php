<?php

declare(strict_types=1);

namespace Docs\Pages\SlideOver;

// #region resources/pages/simple-resources-2
use App\Models\Category;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Width;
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
        return Form::make([TextInput::make($category->name)->required()]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([TextColumn::make($category->name)])->recordActions([
            EditAction::make()->slideOver()->modalWidth(Width::Lg),
            DeleteAction::make(),
        ]);
    }
}
// #endregion resources/pages/simple-resources-2
