<?php

declare(strict_types=1);

namespace Docs\Relations;

use Docs\Models\Supplier;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Supplier> */
final class SupplierResource extends Resource
{
    /** @param list<class-string<RelationManager<Supplier, *>>> $managers */
    public function __construct(private readonly array $managers = [SupplierProducts::class, SupplierNotes::class]) {}

    protected string $model = Supplier::class;

    public function recordTitle(Columns $supplier): Column
    {
        return $supplier->name;
    }

    public function form(Columns $supplier): Form
    {
        return Form::make([TextInput::make($supplier->name)->required()->maxLength(255)]);
    }

    public function table(Columns $supplier): Table
    {
        return Table::make([TextColumn::make($supplier->name)->searchable()]);
    }

    public function relationManagers(): array
    {
        return $this->managers;
    }
}
