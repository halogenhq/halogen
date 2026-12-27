<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags\Tests;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Member> */
final class TeammateResource extends Resource
{
    protected string $model = Member::class;

    public function recordTitle(Columns $member): Column
    {
        return $member->name;
    }

    public function tenantOwnershipRelationship(Columns $member): Relation
    {
        return $member->team;
    }

    public function form(Columns $member): Form
    {
        return Form::make([]);
    }

    public function table(Columns $member): Table
    {
        return Table::make([TextColumn::make($member->name)]);
    }
}
