<?php

declare(strict_types=1);

namespace Docs\Tenancy\Billing;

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

    public function isScopedToTenant(): bool
    {
        return false;
    }

    // #region users-and-access/tenant-pages/billing-3
    public function requiresTenantSubscription(): bool
    {
        return false;
    }
    // #endregion users-and-access/tenant-pages/billing-3
}
