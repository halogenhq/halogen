<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\Publication;

/** @extends RelationManager<Issue, Publication> */
final class RelatesOne extends RelationManager
{
    public function relationship(Columns $owner): Relation
    {
        return $owner->publication;
    }

    public function form(Columns $columns): Form
    {
        return Form::make([]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([]);
    }
}
