<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Newsroom\Editor;

/** @extends \Halogen\Resource<Editor> */
final class PackerResource extends Resource
{
    protected string $model = Editor::class;

    public function tenantOwnershipRelationship(Columns $packer): Relation
    {
        return $packer->publications;
    }

    public function form(Columns $packer): Form
    {
        return Form::make([TextInput::make($packer->name)]);
    }

    public function table(Columns $packer): Table
    {
        return Table::make([TextColumn::make($packer->name)]);
    }
}
