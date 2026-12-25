<?php

declare(strict_types=1);

namespace Docs\Tables\Reordering;

use App\Models\Category;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Notification;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class HookedCategoryResource extends Resource
{
    protected string $model = Category::class;

    public function form(Columns $category): Form
    {
        return Form::make([TextInput::make($category->name)]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([TextColumn::make($category->name)])
            ->withoutPagination()
            ->defaultSort($category->position)
            ->reorderable($category->position);
    }

    // #region tables/reordering/4
    #[\Override]
    public function beforeReorder(array $records): void
    {
        abort_if($records !== [] && $records[0]->parent_id !== null, 403, "The store's menu opens with a top-level category.");
    }

    #[\Override]
    public function afterReorder(array $records): void
    {
        if ($records !== []) {
            Notification::make("{$records[0]->name} opens the store's menu")->send();
        }
    }
    // #endregion tables/reordering/4
}
