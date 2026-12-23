<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\IssueStatus;
use App\Models\Issue;
use App\Models\Meetup;
use App\Models\Post;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\MorphToSelect;
use Halogen\Form\MorphType;
use Halogen\Form\Radio;
use Halogen\Form\RelativeDate;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;
use SortDirection;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Issue> */
final class IssueResource extends Resource
{
    protected string $model = Issue::class;

    private const string TIMEZONE = 'Asia/Ho_Chi_Minh';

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
            MorphToSelect::make($issue->lead, [
                MorphType::make(Post::class, fn (Columns $post) => $post->title)->label(__('Post'))->tableSelect(),
                MorphType::make(Meetup::class, fn (Columns $meetup) => $meetup->title)
                    ->label(__('Meetup'))
                    ->queryUsing(fn (Builder $meetups) => $meetups->whereNull('cancelled_at'))
                    ->optionDescriptionUsing(fn (Meetup $meetup): string => $meetup->starts_at->setTimezone(self::TIMEZONE)->format('l j F Y, H:i')),
            ])->nullable(),
            // The mailing alone marks an issue sent.
            Radio::enum($issue->status)->disabledOptions(IssueStatus::Sent)->inline()->required()->default(IssueStatus::Draft),
            // The newsletter goes out on Monday mornings, by the newsroom's clock.
            DateTimePicker::make($issue->send_at)
                ->timezone(self::TIMEZONE)
                ->withoutSeconds()
                ->default(Date::now(self::TIMEZONE)->next('Monday')->setTime(8, 0))
                ->afterDate(RelativeDate::Now)
                ->visibleWhen(field($issue->status)->eq(IssueStatus::Scheduled))
                ->requiredWhen(field($issue->status)->eq(IssueStatus::Scheduled)),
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
