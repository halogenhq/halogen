<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

use App\Enums\IssueStatus;
use App\Models\Issue;
use Halogen\Action\AssociateAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

/**
 * The newsletter's issues that lead with a record.
 *
 * @template TLead of Model
 *
 * @extends RelationManager<TLead, Issue>
 */
abstract class LedIssues extends RelationManager
{
    public function title(): string
    {
        return __('Issues that led with it');
    }

    public function icon(): Icon
    {
        return Icon::Send;
    }

    public function recordTitle(Columns $issue): Column
    {
        return $issue->subject;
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
            TextColumn::make($issue->send_at)->label(__('Sends'))->dateTime(),
        ])->defaultSort($issue->number, SortDirection::Descending)->recordActions([
            EditAction::make(),
            DissociateAction::make()->visibleUsing(fn (Issue $issue): bool => $issue->status !== IssueStatus::Sent),
        ])->toolbarActions([]);
    }

    public function headerActions(Columns $issue): array
    {
        return [CreateAction::make(), AssociateAction::make()->queryUsing(fn (Builder $issues): Builder => $issues->whereNot('status', IssueStatus::Sent))];
    }

    /** The readers have a sent issue already. */
    public function beforeSave(Model $issue): void
    {
        abort_if($issue->status === IssueStatus::Sent, 409, __("This issue has been sent, so it can't change."));
    }
}
