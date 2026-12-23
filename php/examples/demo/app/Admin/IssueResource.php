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
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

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
            TextInput::make($issue->number)->required(),
            TextInput::make($issue->subject)->required()->maxLength(150),
        ]);
    }

    public function table(Columns $issue): Table
    {
        return Table::make([
            TextColumn::make($issue->number),
            TextColumn::make($issue->subject),
            TextColumn::make($issue->status),
            TextColumn::make($issue->send_at),
            TextColumn::make($issue->sent_at),
        ]);
    }

    public function beforeSave(Model $issue): void
    {
        abort_if($issue->status === IssueStatus::Sent, 409, __("This issue has been sent, so it can't change."));
    }
}
