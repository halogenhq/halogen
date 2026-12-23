<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Derive;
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

    public function isSimple(): bool
    {
        return true;
    }

    public function tenantOwnershipRelationship(Columns $category): Relation
    {
        return $category->publication;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            TextInput::make($category->name)->required()->maxLength(255),
            TextInput::make($category->slug)
                ->deriveFrom($category->name, Derive::Slug)
                ->hint(__('Follows the name until you edit it'))
                ->prefix('/categories/')
                ->required()
                ->maxLength(255)
                ->unique(),
            Select::relationship($category->parent->name)->label(__('Parent')),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name)->sortable()->searchable(),
            TextColumn::make($category->slug),
            TextColumn::count($category->posts)->label(__('Posts'))->sortable(),
        ])->defaultSort($category->position);
    }
}
