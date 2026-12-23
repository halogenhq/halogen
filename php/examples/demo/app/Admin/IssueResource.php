<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\IssueStatus;
use App\Models\Issue;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

/** @extends \Halogen\Resource<Issue> */
final class IssueResource extends Resource
{
    protected string $model = Issue::class;

    public function recordTitle(Columns $issue): Column
    {
        return $issue->subject;
    }

    public function tenantOwnershipRelationship(Columns $issue): Relation
    {
        return $issue->publication;
    }

    public function form(Columns $issue): Form
    {
        return Form::make([
            TextInput::make($issue->number)->required()->minValue(1)->unique()->disabledOn(Operation::Edit),
            TextInput::make($issue->subject)->required()->maxLength(150),
        ]);
    }

    public function table(Columns $issue): Table
    {
        return Table::make([
            TextColumn::make($issue->number)->prefix('#')->sortable(),
            TextColumn::make($issue->subject)->searchable()->limit(60),
            TextColumn::make($issue->status)->badge()->labels(IssueStatus::options())->colors([
                IssueStatus::Scheduled->value => Color::Warning,
                IssueStatus::Sent->value => Color::Success,
            ]),
            TextColumn::make($issue->send_at)->label(__('Sends'))->dateTime()->sortable(),
            TextColumn::make($issue->sent_at)->label(__('Sent'))->dateTime()->sortable(),
        ])->defaultSort($issue->number, SortDirection::Descending);
    }

    public function beforeSave(Model $issue): void
    {
        abort_if($issue->status === IssueStatus::Sent, 409, __("This issue has been sent, so it can't change."));
    }
}
