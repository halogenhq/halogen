<?php

declare(strict_types=1);

namespace Docs\ActivityLog;

use App\Models\Category;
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

    // #region resources/activity-log/without
    public function hasActivityLog(): bool
    {
        return false;
    }
    // #endregion resources/activity-log/without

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
        ]);
    }
}
