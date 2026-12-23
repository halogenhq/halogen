<?php

declare(strict_types=1);

namespace Docs\Pages\InModal;

// #region resources/pages/view-page-5
use App\Models\Category;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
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
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name)->searchable(),
        ])->recordActions([
            ActionGroup::make([
                ViewAction::make()->inModal(),
                EditAction::make(),
                DeleteAction::make(),
            ]),
        ]);
    }
}
// #endregion resources/pages/view-page-5
