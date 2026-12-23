<?php

declare(strict_types=1);

namespace Docs\Tenancy;

// #region users-and-access/tenancy/ownership-4
use App\Models\Supplier;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Supplier> */
final class SupplierResource extends Resource
{
    protected string $model = Supplier::class;

    public function recordTitle(Columns $supplier): Column
    {
        return $supplier->name;
    }

    public function form(Columns $supplier): Form
    {
        return Form::make([
            TextInput::make($supplier->name)->required()->maxLength(255),
            TextInput::make($supplier->email)->email()->required(),
        ]);
    }

    public function table(Columns $supplier): Table
    {
        return Table::make([
            TextColumn::make($supplier->name)->searchable(),
            TextColumn::make($supplier->email),
        ]);
    }

    public function tenantOwnershipRelationship(Columns $supplier): Relation
    {
        return $supplier->stores;
    }
}
// #endregion users-and-access/tenancy/ownership-4
