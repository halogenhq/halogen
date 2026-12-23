<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Tag> */
class TagResource extends Resource
{
    protected string $model = Tag::class;

    public function isSimple(): bool
    {
        return true;
    }

    public function tenantOwnershipRelationship(Columns $tag): Relation
    {
        return $tag->publication;
    }

    public function recordTitle(Columns $tag): Column
    {
        return $tag->name;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([
            TextInput::make($tag->name)->required()->maxLength(120),
        ]);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([TextColumn::make($tag->name)]);
    }
}
