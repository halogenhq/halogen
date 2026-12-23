<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Issue> */
class IssueResource extends Resource
{
    protected string $model = Issue::class;

    public function tenantOwnershipRelationship(Columns $issue): Relation
    {
        return $issue->publication;
    }

    public function recordTitle(Columns $issue): Column
    {
        return $issue->title;
    }

    public function version(Columns $issue): Column
    {
        return $issue->revision;
    }

    public function formLocked(Model $issue): ?string
    {
        return $issue->title === 'Archived' ? 'It is in the archive.' : null;
    }

    public function relationManagers(): array
    {
        return [IssueSeries::class];
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::view(), SubNavigationPage::edit(), SubNavigationPage::relation(IssueArticles::class)];
    }

    public function form(Columns $issue): Form
    {
        return Form::make([
            TextInput::make($issue->title)->required()->maxLength(120),
            TextInput::make($issue->note)->nullable()->visibleFor('annotate'),
        ]);
    }

    public function table(Columns $issue): Table
    {
        return Table::make([TextColumn::make($issue->title)]);
    }
}
