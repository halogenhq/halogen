<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Actions\SendIssue;
use App\Admin\Widgets\IssueReach;
use App\Enums\IssueStatus;
use App\Events\IssueReachedReaders;
use App\Models\Issue;
use App\Models\Meetup;
use App\Models\Post;
use Halogen\Action\EditAction;
use Halogen\Action\Page;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Callout;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\MorphToSelect;
use Halogen\Form\MorphType;
use Halogen\Form\Radio;
use Halogen\Form\RelativeDate;
use Halogen\Form\Step;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Form\UnorderedList;
use Halogen\Form\Wizard;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Schema\Status;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Lang;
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

    public function navigationGroup(): string
    {
        return Desk::Audience->value;
    }

    public function navigationIcon(): Icon
    {
        return Icon::Send;
    }

    public function navigationSort(): int
    {
        return 2;
    }

    public function formLocked(Model $issue): ?string
    {
        return $issue->status === IssueStatus::Sent ? Lang::string("This issue has been sent, so it can't change.") : null;
    }

    public function form(Columns $issue): Form
    {
        return Form::make([
            Wizard::make([
                Step::make(__('Compose'))->key('compose')->description(__("The subject line and the editor's note."))->icon(Icon::PenLine)->schema([
                    TextInput::make($issue->number)->required()->minValue(1)->unique()->disabledOn(Operation::Edit),
                    TextInput::make($issue->subject)->required()->maxLength(150),
                    MorphToSelect::make($issue->lead, [
                        MorphType::make(Post::class, fn (Columns $post) => $post->title)->label(__('Post'))->tableSelect(),
                        MorphType::make(Meetup::class, fn (Columns $meetup) => $meetup->title)
                            ->label(__('Meetup'))
                            ->queryUsing(fn (Builder $meetups) => $meetups->whereNull('cancelled_at'))
                            ->optionDescriptionUsing(fn (Meetup $meetup): string => $meetup->starts_at->setTimezone(self::TIMEZONE)->format('l j F Y, H:i')),
                    ])->nullable(),
                ]),
                Step::make(__('Sending time'))->key('sending-time')->description(__('When the issue goes out.'))->icon(Icon::CalendarClock)->schema([
                    Callout::make(__('Issues go out on Hanoi time'))
                        ->description(__('The send time is Asia/Ho_Chi_Minh, whatever your own time zone.'))
                        ->status(Status::Warning),
                    // What the editor checks first, since nobody takes a sent issue back.
                    UnorderedList::make([
                        __('Send a test issue to yourself and read it on a phone.'),
                        __("Check that every story's link opens."),
                        __("Confirm the sponsor's blurb with them."),
                    ]),
                    ToggleButtons::boolean($issue->track_opens)->required()->default(false),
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
                ]),
            ])->skippableOn(Operation::Edit),
        ]);
    }

    public function viewHeaderActions(Columns $issue): array
    {
        return [SendIssue::class, EditAction::make()];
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
            TextColumn::make($issue->send_at)->label(__('Sends'))->dateTime()->timezone(self::TIMEZONE)->sortable(),
            TextColumn::make($issue->sent_at)->label(__('Sent'))->dateTime()->sortable(),
        ])
            ->defaultSort($issue->number, SortDirection::Descending)
            // The desk watches a send reach its readers.
            ->liveOnChannel(IssueReachedReaders::class, 'issues.{tenant}')
            ->autoRefresh();
    }

    /** The editor follows the send on the page where they started it. */
    public function headerWidgets(): array
    {
        return [IssueReach::make()->on(Page::View)->eager()->live(Issue::class)];
    }
}
