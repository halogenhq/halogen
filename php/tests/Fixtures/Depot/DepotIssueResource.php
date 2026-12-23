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

/** @extends \Halogen\Resource<DepotIssue> */
final class DepotIssueResource extends Resource
{
    protected string $model = DepotIssue::class;

    public function slug(): string
    {
        return 'issues';
    }

    public function tenantOwnershipRelationship(Columns $issue): Relation
    {
        return $issue->publication;
    }

    public function form(Columns $issue): Form
    {
        return Form::make([TextInput::make($issue->title)->required()]);
    }

    public function table(Columns $issue): Table
    {
        return Table::make([TextColumn::make($issue->title)]);
    }

    public function relationManagers(): array
    {
        return [IssueOrders::class];
    }
}
