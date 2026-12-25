<?php

declare(strict_types=1);

namespace Docs\Hooks;

use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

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
            TextInput::make($category->name)->required()->maxLength(255),
            TextInput::make($category->slug)->required()->maxLength(255)->unique(),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name)->sortable()->searchable(),
        ]);
    }

    // #region resources/lifecycle-hooks/publishing
    private function checkMenu(): void
    {
        if (Cache::has('storefront.publishing')) {
            throw new ConflictHttpException('Wait for the menu to finish publishing.');
        }
    }
    // #endregion resources/lifecycle-hooks/publishing

    // #region resources/lifecycle-hooks/check
    #[\Override]
    public function beforeCreate(Model $category): void
    {
        $this->checkMenu();
    }

    #[\Override]
    public function beforeSave(Model $category): void
    {
        $this->checkMenu();
    }
    // #endregion resources/lifecycle-hooks/check

    // #region resources/lifecycle-hooks/forget
    private function refreshMenu(): void
    {
        DB::afterCommit(fn () => Cache::forget('storefront.menu'));
    }
    // #endregion resources/lifecycle-hooks/forget

    // #region resources/lifecycle-hooks/refresh
    #[\Override]
    public function afterCreate(Model $category): void
    {
        $this->refreshMenu();
    }

    #[\Override]
    public function afterSave(Model $category): void
    {
        $this->refreshMenu();
    }
    // #endregion resources/lifecycle-hooks/refresh
}
