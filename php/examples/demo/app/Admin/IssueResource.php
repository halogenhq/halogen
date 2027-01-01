<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Actions\SendIssue;
use App\Admin\Actions\SendTestIssue;
use App\Admin\Items\HeadingBlock;
use App\Admin\Items\SponsorBlock;
use App\Admin\Items\StoryBlock;
use App\Admin\Widgets\IssueReach;
use App\Enums\IssueStatus;
use App\Events\IssueReachedReaders;
use App\Models\Issue;
use App\Models\Meetup;
use App\Models\Post;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\Page;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;
use Halogen\Form\Callout;
use Halogen\Form\DateTimePicker;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\MorphToSelect;
use Halogen\Form\MorphType;
use Halogen\Form\Radio;
use Halogen\Form\RelativeDate;
use Halogen\Form\RichEditor;
use Halogen\Form\Select;
use Halogen\Form\Slot;
use Halogen\Form\Step;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Form\UnorderedList;
use Halogen\Form\Wizard;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Schema\RichEditorTool;
use Halogen\Schema\Status;
use Halogen\Table\Nulls;
use Halogen\Table\ProgressColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\UntranslatedFilter;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Database\Eloquent\Builder as Query;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Lang;
use SortDirection;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Issue> */
#[Navigation(icon: Icon::Send, group: Desk::Audience, sort: 2)]
final class IssueResource extends Resource
{
    private const string TIMEZONE = 'Asia/Ho_Chi_Minh';

    public function recordTitle(Columns $issue): Column
    {
        return $issue->subject;
    }

    /** The editors plan the issue in it. */
    public function hasDiscussions(): bool
    {
        return true;
    }

    public function tenantOwnershipRelationship(Columns $issue): Relation
    {
        return $issue->publication;
    }

    public function formLocked(Model $issue): ?string
    {
        return $issue->status === IssueStatus::Sent ? Lang::string("This issue has been sent, so it can't change") : null;
    }

    public function ai(Columns $issue): AiAccess
    {
        return AiAccess::read()->action(SendIssue::class);
    }

    /** The newsletter's scheduler sends the week's issue. */
    public function api(Columns $issue): ApiAccess
    {
        return ApiAccess::read()->action(SendIssue::class);
    }

    public function form(Columns $issue): Form
    {
        return Form::make([
            Wizard::make([
                Step::make(__('Compose'))->key('compose')->icon(Icon::PenLine)->schema([
                    TextInput::make($issue->number)
                        ->defaultUsing(fn (): int => ($this->scopedQuery()->latest('number')->first()->number ?? 0) + 1)
                        ->required()
                        ->minValue(1)
                        ->unique()
                        ->disabledOn(Operation::Edit),
                    TextInput::make($issue->subject)->required()->maxLength(150)->mergeTags(['first_name' => __('First name')]),
                    TextInput::make($issue->preheader)
                        ->translatable()
                        ->maxLength(150)
                        ->helperText(__('Shown after the subject in the inbox')),
                    MorphToSelect::make($issue->lead, [
                        MorphType::make(Post::class, fn (Columns $post) => $post->title)->label(__('Post'))->tableSelect(),
                        MorphType::make(Meetup::class, fn (Columns $meetup) => $meetup->title)
                            ->label(__('Meetup'))
                            ->queryUsing(fn (Query $meetups) => $meetups->whereNull('cancelled_at'))
                            ->optionDescriptionUsing(fn (Meetup $meetup): string => $meetup->starts_at->setTimezone(self::TIMEZONE)->format('l j F Y, H:i')),
                    ])->nullable(),
                    // Email clients mangle tables, so its toolbar has none.
                    RichEditor::make($issue->intro)
                        ->label(__("Editor's note"))
                        ->nullable()
                        ->toolbarButtons([
                            [RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Link],
                            [RichEditorTool::BulletList, RichEditorTool::OrderedList],
                            [RichEditorTool::MergeTags],
                            [RichEditorTool::Undo, RichEditorTool::Redo],
                        ])
                        ->mergeTags(['first_name' => __('First name'), 'email' => __('Email')])
                        // The stories start on the first screen.
                        ->maxLength(400)
                        ->belowContent(Slot::characterCount()),
                ]),
                Step::make(__('Sections'))->key('sections')->icon(Icon::LayoutList)->schema([$this->sections($issue)]),
                Step::make(__('Sending time'))->key('sending-time')->icon(Icon::CalendarClock)->schema([
                    Callout::make(__('Sent on Hanoi time'))
                        ->description(__('Not your own time zone'))
                        ->status(Status::Warning),
                    // What the editor checks first, since nobody takes a sent issue back.
                    UnorderedList::make([
                        __('Send a test issue to yourself and read it on a phone'),
                        __("Check that every story's link opens"),
                        __("Confirm the sponsor's blurb with them"),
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

    /** @param Columns<Issue> $issue */
    private function sections(Columns $issue): Builder
    {
        return Builder::make($issue->sections)->blocks([
            BuilderBlock::make('heading', HeadingBlock::class, fn (Columns $heading): array => [
                TextInput::make($heading->content)->label(__('Heading'))->hiddenLabel()->required()->maxLength(100),
            ])->label(__('Heading'))->icon(Icon::Heading2),
            BuilderBlock::make('story', StoryBlock::class, fn (Columns $story): array => [
                Select::records($story->post_id, Post::class, fn (Columns $post) => $post->title)
                    ->label(__('Post'))
                    ->searchable()
                    ->nullable()
                    ->helperText(__('Only if the magazine published it'))
                    ->afterStateUpdated(fn (FormState $state) => $this->fillStory($state, $story)),
                TextInput::make($story->title)->required()->maxLength(150),
                Textarea::make($story->summary)->required()->rows(3)->maxLength(500),
                TextInput::make($story->url)->label(__('URL'))->required()->url(),
            ])->label(__('Story'))->icon(Icon::Newspaper),
            BuilderBlock::make('sponsor', SponsorBlock::class, fn (Columns $sponsor): array => [
                TextInput::make($sponsor->name)->required()->maxLength(100),
                TextInput::make($sponsor->url)->label(__('URL'))->required()->url(),
                Textarea::make($sponsor->blurb)->required()->maxLength(300)->columnSpanFull(),
                FileUpload::make($sponsor->logo)->image()->disk('public')->directory('sponsors')->maxSize(1_024),
            ])->label(__('Sponsor'))->icon(Icon::BadgeDollarSign)->maxItems(1)->columns(2),
        ])
            ->blockIcons()
            ->addActionLabel(__('Add a section'))
            ->addBetween()
            ->requiresDeleteConfirmation()
            ->maxItems(20)
            ->cloneable()
            ->collapsed();
    }

    /**
     * Starts a story from one of the issue's magazine's posts, which the editor then rewrites for the newsletter.
     *
     * @param  Columns<StoryBlock>  $story
     */
    private function fillStory(FormState $state, Columns $story): void
    {
        $post = Post::query()
            ->where('publication_id', app(CurrentTenant::class)->get()?->getKey())
            ->find($state->get($story->post_id));
        if ($post === null) {
            return;
        }
        $state->set($story->title, $post->title);
        if ($post->excerpt !== null) {
            $state->set($story->summary, $post->excerpt);
        }
        if ($post->canonical_url !== null) {
            $state->set($story->url, $post->canonical_url);
        }
    }

    public function viewHeaderActions(Columns $issue): array
    {
        return [SendTestIssue::class, SendIssue::class, EditAction::make()];
    }

    public function table(Columns $issue): Table
    {
        return Table::make([
            TextColumn::make($issue->number)->prefix('#')->sortable(),
            TextColumn::make($issue->subject)->searchable()->limit(60)->cardTitle(),
            TextColumn::make($issue->preheader)->translatable()->limit(60)->placeholder(__('No preheader'))->toggleableHiddenByDefault(),
            TextColumn::enum($issue->status)->badge()->colors([
                IssueStatus::Scheduled->value => Color::Warning,
                IssueStatus::Sent->value => Color::Success,
            ])->cardBadge(),
            TextColumn::make($issue->send_at)->label(__('Sends'))->dateTime()->timezone(self::TIMEZONE)->sortable()->sortNulls(Nulls::First)->cardMeta(),
            TextColumn::make($issue->sent_at)->label(__('Sent'))->dateTime()->sortable()->cardMeta(),
            ProgressColumn::make($issue->reached)->label(__('Readers reached'))->max($issue->readers)->cardMeta(),
        ])
            // What the desk translates before an issue is scheduled.
            ->filters([UntranslatedFilter::make($issue->preheader)->label(__('Preheader not translated into'))])
            ->defaultSort($issue->number, SortDirection::Descending)
            // The desk watches a send reach its readers.
            ->liveOnChannel(IssueReachedReaders::class, 'issues.{tenant}')
            ->autoRefresh()
            // Issues take their numbers one at a time.
            ->withoutCreateAnother()
            ->recordActions([SendTestIssue::class, EditAction::make(), DeleteAction::make()]);
    }

    /** The editor follows the send on the page where they started it. */
    public function headerWidgets(): array
    {
        return [IssueReach::make()->on(Page::View)->eager()->live(Issue::class)];
    }
}
