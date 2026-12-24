<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Actions\ChangeAuthor;
use App\Admin\Actions\CopyCategoryToSelected;
use App\Admin\Actions\Feature;
use App\Admin\Actions\Publish;
use App\Admin\Actions\PublishNow;
use App\Admin\Actions\PublishSelected;
use App\Admin\Actions\SubmitForReview;
use App\Admin\Actions\SyncPartnerFeed;
use App\Admin\Blocks\MeetupCard;
use App\Admin\Filters\ReadingTime;
use App\Admin\Filters\ReviewWait;
use App\Admin\Pages\SeoPreviewPage;
use App\Admin\RelationManagers\PostComments;
use App\Admin\RelationManagers\PostIssues;
use App\Admin\RelationManagers\PostTags;
use App\Admin\Widgets\PostsPerWeek;
use App\Enums\Role;
use App\Enums\Stage;
use App\Enums\Visibility;
use App\Models\Category;
use App\Models\Comment;
use App\Models\Post;
use App\Models\Tag;
use App\Models\User;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ExportAction;
use Halogen\Action\ImportAction;
use Halogen\Action\Page;
use Halogen\Action\UrlAction;
use Halogen\Ai\ActionTool;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Entries\IconEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;
use Halogen\Form\Checkbox;
use Halogen\Form\DatePicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\FileUpload;
use Halogen\Form\Flex;
use Halogen\Form\Form;
use Halogen\Form\Grid;
use Halogen\Form\Group;
use Halogen\Form\Markdown;
use Halogen\Form\Radio;
use Halogen\Form\RichEditor;
use Halogen\Form\RichEditorNode;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\Slot;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Form\ToolbarButtonGroup;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Resource;
use Halogen\Schema\Alignment;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\CustomColor;
use Halogen\Schema\DateFormat;
use Halogen\Schema\Derive;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\FontFamily;
use Halogen\Schema\FontWeight;
use Halogen\Schema\Icon;
use Halogen\Schema\IconSize;
use Halogen\Schema\Operation;
use Halogen\Schema\PageHeading;
use Halogen\Schema\RichEditorTool;
use Halogen\Schema\SearchMode;
use Halogen\Schema\Status;
use Halogen\Schema\TextSize;
use Halogen\Schema\Width;
use Halogen\Table\Board;
use Halogen\Table\CheckboxColumn;
use Halogen\Table\ColumnGroup;
use Halogen\Table\DateFilter;
use Halogen\Table\FiltersGrid;
use Halogen\Table\FormFilter;
use Halogen\Table\Group as RecordGroup;
use Halogen\Table\IconColumn;
use Halogen\Table\ImageColumn;
use Halogen\Table\Indicator;
use Halogen\Table\QueryFilter;
use Halogen\Table\SelectColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\Sort;
use Halogen\Table\Sum;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Table\ToggleColumn;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Auth\Access\Response;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\URL;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Post> */
class PostResource extends Resource
{
    use RefusesTakenSlug;

    protected string $model = Post::class;

    // The day The Forge first went out.
    private const string FOUNDED_ON = '2019-04-01';

    public function pageHeading(Page $page): ?PageHeading
    {
        return $page === Page::Index ? new PageHeading(subheading: __('Every post of the title, from pitch to publication.')) : null;
    }

    /** Writers reach their own posts alone. */
    public function query(Builder $query): Builder
    {
        $user = Auth::user();
        // The list colors each post's section.
        $query->with('category');

        return match (true) {
            ! $user instanceof User => $query->whereRaw('1 = 0'),
            $user->role->isWriter() => $query->where('user_id', $user->id),
            default => $query,
        };
    }

    /** A closed tab never costs a writer the post that they are drafting. */
    public function autosave(): int
    {
        return 5;
    }

    /** The writer and the reviewer talk a post over beside its text. */
    public function hasDiscussions(): bool
    {
        return true;
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    public function version(Columns $post): Column
    {
        return $post->lock_version;
    }

    public function tenantOwnershipRelationship(Columns $post): Relation
    {
        return $post->publication;
    }

    public function isRestorable(): bool
    {
        return true;
    }

    public function navigationGroup(): string
    {
        return Desk::Newsroom->value;
    }

    public function navigationIcon(): Icon
    {
        return Icon::Newspaper;
    }

    public function maxContentWidth(): Width
    {
        return Width::Full;
    }

    public function navigationSort(): int
    {
        return 1;
    }

    /** An editor's AI client checks the posts, tags them and publishes the ready ones. What a writer earns never reaches one. */
    public function ai(Columns $post): AiAccess
    {
        return AiAccess::read()
            ->update()
            ->actionTool(Publish::class, ActionTool::make()->description('Publishes the post for readers: now, or at `published_at` when the editor gives a time.'))
            ->bulkAction(PublishSelected::class)
            ->relationManager(PostTags::class)
            ->withoutFields([$post->fee])
            ->description("The magazine's articles, from a writer's draft through review to publication.");
    }

    /** The search-engine script rewrites the SEO titles. What a writer earns is no script's business. */
    public function api(Columns $post): ApiAccess
    {
        return ApiAccess::read()->update()->withoutFields([$post->fee]);
    }

    public function globalSearch(Columns $post): GlobalSearch
    {
        return GlobalSearch::make([$post->title, $post->excerpt])
            ->queryUsing(fn (Builder $query): Builder => $query->with(['user', 'category']))
            ->detailsUsing(fn (Post $post): array => [
                __('Author') => $post->user->name ?? '',
                __('Category') => $post->category->name ?? __('Uncategorized'),
            ]);
    }

    public function form(Columns $post): Form
    {
        $reviewer = new Columns(User::class);

        return Form::make([
            // Side by side once the form has 48 rem, which leaves the writing column a readable measure.
            Flex::make()->from(ContainerSize::ThreeXl)->schema([
                Group::make()->schema([
                    Section::make(__('Content'))->schema([
                        TextInput::make($post->title)->required()->maxLength(255)->autofocus(),
                        Textarea::make($post->excerpt)
                            ->rows(3)
                            ->autosize()
                            ->nullable()
                            ->maxLength(500)
                            ->requiredIf($post->stage, Stage::Ready)
                            ->helperText(__("The teaser under the headline, which a post needs before it's ready."))
                            ->belowContent(Slot::characterCount()),
                        $this->content($post),
                        // Covers are licensed: the `local` disk is private, and the previews use signed URLs that expire. The website's
                        // cover slot is 16:9 and 640 pixels wide.
                        FileUpload::make($post->cover)
                            ->image()
                            ->disk('local')
                            ->directory('covers')
                            ->acceptedFileTypes('image/jpeg', 'image/png', 'image/webp')
                            ->maxSize(2_048)
                            ->imageAspectRatio('16:9')
                            ->imageDimensions(minWidth: 640),
                        Checkbox::make($post->cover_licensed)
                            ->label(__('Licensed cover'))
                            ->helperText(__('The magazine holds the rights to this cover.'))
                            ->accepted()
                            ->visibleWhen(field($post->cover)->filled()),
                    ]),
                    Section::make(__('Details'))->columns(2)->schema([
                        Select::relationship($post->user->name)->label(__('Author'))->hiddenOn(Operation::Create)->readOnly(),
                        Select::belongsToMany($post->tags->name)->label(__('Tags'))->createOptionForm(),
                        Select::relationship($post->category->name)->label(__('Category'))->nullable()->editableFor('filePosts'),
                        Select::make($post->subcategory_id)
                            ->label(__('Subcategory'))
                            ->nullable()
                            ->optionsUsing($this->subcategories(...), $post->category_id)
                            ->editableFor('filePosts'),
                        Select::relationship($post->reviewer->name)
                            ->label(__('Reviewer'))
                            ->nullable()
                            ->queryUsing(fn (Builder $staff) => $staff->whereNotNull('email_verified_at'))
                            ->searchableColumns($reviewer->name, $reviewer->email)
                            ->optionLabelUsing(fn (User $reviewer): string => "{$reviewer->name} ({$reviewer->email})")
                            ->editableFor('assignReviewer')
                            ->visibleWhen(field($post->stage)->isIn([Stage::InReview, Stage::Ready])),
                        TextInput::make($post->reading_time)->minValue(1)->maxValue(600)->suffix('min'),
                        TextInput::make($post->fee)
                            ->money('VND')
                            ->minValue(0)
                            ->helperText(__('What the magazine pays a freelance writer.'))
                            ->visibleFor('viewFee'),
                        Grid::make()->columns(['default' => 2])->columnSpanFull()->schema([
                            TextEntry::make($post->created_at)->label(__('Created'))->dateTime()->hiddenOn(Operation::Create),
                            TextEntry::computed('word_count', self::words(...))->label(__('Words'))->hiddenOn(Operation::Create),
                        ]),
                    ]),
                ]),
                Group::make()->withoutGrow()->schema([
                    Section::make(__('Publishing'))->icon(Icon::Send)->collapsible()->headerActions([PublishNow::class])->schema([
                        ToggleButtons::enum($post->stage)->default(Stage::Draft)->columns(['default' => 2]),
                        Checkbox::make($post->published)->editableFor('publishPosts'),
                        DateTimePicker::make($post->published_at)
                            ->minDate(Carbon::parse(self::FOUNDED_ON))
                            ->visibleWhen(field($post->published)->isTrue())
                            ->editableFor('publishPosts'),
                        DatePicker::make($post->expires_on)->helperText(__('The last day the post is shown.')),
                        Radio::enum($post->visibility)->descriptions(Visibility::descriptions())->default(Visibility::Public)->inline(),
                        Checkbox::make($post->comments_enabled)->label(__('Comments'))->default(true),
                        Checkbox::make($post->featured)->helperText(__('Pin the post to the top of the home page.'))->visibleFor('feature'),
                    ]),
                    Section::make(__('Search engines'))->icon(Icon::Search)->collapsed()->schema([
                        TextInput::make($post->seo_title)
                            ->label(__('SEO title'))
                            ->deriveFrom($post->title, Derive::Copy)
                            ->nullable()
                            ->maxLength(255)
                            ->helperText(__('Follows the title until edited.')),
                        TextInput::make($post->canonical_url)
                            ->label(__('Canonical URL'))
                            ->url()
                            ->nullable()
                            ->disabled()
                            ->hint(Markdown::make(__('Set on **import**')))
                            ->hintColor(Color::Info)
                            ->hintIcon(Icon::Lock)
                            ->hintIconTooltip(__('An imported post points search engines at the address where it first ran.')),
                    ]),
                ]),
            ]),
        ])->tableOfContents();
    }

    /**
     * Images stay on the private disk. Once the editor passes the post as ready, its text is frozen.
     *
     * @param  Columns<Post>  $post
     */
    private function content(Columns $post): RichEditor
    {
        return RichEditor::make($post->content)
            ->nullable()
            ->collaborative()
            ->disabledWhen(field($post->stage)->eq(Stage::Ready))
            ->hint(__('Locked while the post is Ready.'))
            ->toolbarButtons([
                [RichEditorTool::Bold, RichEditorTool::Italic, RichEditorTool::Strike, RichEditorTool::Code, RichEditorTool::Highlight, RichEditorTool::Small, RichEditorTool::Link],
                [ToolbarButtonGroup::make(__('Heading'), [RichEditorTool::H2, RichEditorTool::H3, RichEditorTool::H4])->textualButtons(), RichEditorTool::Lead],
                [RichEditorTool::Blockquote, RichEditorTool::CodeBlock, RichEditorTool::BulletList, RichEditorTool::OrderedList],
                [RichEditorTool::Table, RichEditorTool::Grid, RichEditorTool::Details, RichEditorTool::AttachFiles, RichEditorTool::CustomBlocks],
                [RichEditorTool::Undo, RichEditorTool::Redo],
            ])
            ->floatingToolbar(
                RichEditorNode::Table,
                RichEditorTool::TableAddColumnAfter,
                RichEditorTool::TableDeleteColumn,
                RichEditorTool::TableAddRowAfter,
                RichEditorTool::TableDeleteRow,
                RichEditorTool::TableToggleHeaderRow,
                RichEditorTool::TableDelete,
            )
            ->floatingToolbar(RichEditorNode::Grid, RichEditorTool::GridAddColumnAfter, RichEditorTool::GridDeleteColumn, RichEditorTool::GridDelete)
            ->customBlocks(MeetupCard::class)
            ->mentions(User::class, fn (Columns $user) => $user->name, fn (Columns $user): array => [$user->name, $user->email])
            ->minHeight('20rem')
            ->resizableImages()
            ->fileAttachmentsDisk('local')
            ->fileAttachmentsDirectory('posts')
            ->fileAttachmentsAcceptedFileTypes('image/jpeg', 'image/png', 'image/webp')
            ->fileAttachmentsMaxSize(4_096)
            // Another article may show the same image.
            ->withoutDeletingFilesWithRecord()
            ->columnSpanFull();
    }

    public function infolist(Columns $post): Infolist
    {
        return Infolist::make([
            Flex::make()->from(ContainerSize::ThreeXl)->schema([
                Group::make()->schema([
                    Section::make(__('Article'))->schema([
                        TextEntry::make($post->excerpt)->lineClamp(3)->placeholder(__('No excerpt yet'))->columnSpanFull(),
                        // The article as readers get it, whose photos stay on the private disk.
                        TextEntry::make($post->content)
                            ->html()
                            ->customBlocks(MeetupCard::class)
                            ->fileAttachmentsDisk('local')
                            ->label(__('Article'))
                            ->hiddenLabel()
                            ->placeholder(__('Not written yet'))
                            ->columnSpanFull(),
                        // Its disk is private, and a cover whose file a cleanup deleted reads as no cover.
                        ImageEntry::make($post->cover)->alt(__('Cover'))->disk('local')->checkFileExistence()->placeholder(__('No cover'))->columnSpanFull(),
                    ]),
                    Section::make(__('Comments'))->lazy()->key('comments')->schema([
                        RepeatableEntry::relationship($post->comments)
                            ->label(__('Comments'))
                            ->hiddenLabel()
                            ->placeholder(__('No comments yet'))
                            ->columns(['default' => 1, 'md' => 4])
                            ->schema(Comment::class, fn (Columns $comment): array => [
                                TextEntry::make($comment->body)->hiddenLabel()->columnSpan(3),
                                TextEntry::make($comment->created_at)
                                    ->label(__('Written'))
                                    ->hiddenLabel()
                                    ->since()
                                    ->size(TextSize::Xs)
                                    ->color(Color::Gray)
                                    ->alignment(Alignment::End),
                            ])
                            ->columnSpanFull(),
                    ]),
                ]),
                Group::make()->withoutGrow()->schema([
                    // Where the post stands comes first on a phone too.
                    Section::make(__('Publishing'))->columns(['default' => 2, 'lg' => 3])->columnOrder(-1)->schema([
                        TextEntry::make($post->stage)->badge()->labels(Stage::options())->colors(Stage::colors())->icons(Stage::icons()),
                        IconEntry::make($post->visibility)->icons(Visibility::icons())->colors(Visibility::colors())->labels(Visibility::options())->size(IconSize::Sm),
                        IconEntry::boolean($post->published)->size(IconSize::Sm),
                        TextEntry::make($post->published_at)->since()->dateTooltip()->placeholder(__('Not published')),
                        TextEntry::make($post->expires_on)->date()->placeholder(__('No expiry')),
                        TextEntry::make($post->fee)->money('VND')->placeholder(__('No fee'))->visibleFor('viewFee'),
                    ]),
                    Section::make(__('Details'))->columns(['default' => 2])->schema([
                        TextEntry::relationship($post->user->name)->label(__('Author'))->avatar()->suffixAction(ChangeAuthor::class)->columnSpanFull(),
                        TextEntry::relationship($post->tags->handle)
                            ->label(__('Tags'))
                            ->badge()
                            ->prefix('#')
                            ->limitList(5)
                            ->expandableLimitedList()
                            ->placeholder(__('No tags'))
                            ->columnSpanFull(),
                        TextEntry::make($post->reading_time)->numeric(0)->suffix(' '.__('min'))->placeholder(__('Not timed')),
                        TextEntry::computed('word_count', self::words(...))->label(__('Words'))->tooltip(__('Counted from the content')),
                        TextEntry::make($post->created_at)->label(__('Created'))->since(),
                        TextEntry::make($post->updated_at)->label(__('Updated'))->dateTime(),
                    ]),
                    Section::make(__('Search engines'))->schema([
                        TextEntry::make($post->seo_title)->label(__('SEO title'))->limit(60)->placeholder(__('The title'))->columnSpanFull(),
                        TextEntry::make($post->slug)->fontFamily(FontFamily::Mono)->copyable()->columnSpanFull(),
                        TextEntry::make($post->canonical_url)
                            ->label(__('Canonical URL'))
                            ->placeholder(__('Written here'))
                            ->copyable()
                            ->suffixAction($this->openOriginal())
                            ->columnSpanFull(),
                    ]),
                ]),
            ]),
        ]);
    }

    public function table(Columns $post): Table
    {
        $reviewer = new Columns(User::class);

        return Table::make([
            TextColumn::make($post->id)->label(__('ID'))->sortable()->toggleableHiddenByDefault(),
            TextColumn::make($post->title)->description($post->excerpt)->weight(FontWeight::Semibold)->iconUsing(fn (Post $post): ?Icon => $post->featured ? Icon::Pin : null)->sortable()->searchable()->cardTitle(),
            TextColumn::make($post->slug)->fontFamily(FontFamily::Mono)->size(TextSize::Xs)->toggleableHiddenByDefault(),
            TextColumn::make($post->stage)->badge()->labels(Stage::options())->colors(Stage::colors())->iconUsing(fn (Post $post): Icon => $post->stage->icon())->toggleable()->cardBadge(),
            TextColumn::relationship($post->user->name)->label(__('Author'))->avatar()->urlToRelated()->sortable()->searchable()->cardMeta(),
            SelectColumn::relationship($post->category->name)->label(__('Category'))->placeholder(__('Uncategorized'))->nullable()->searchableOptions()
                ->colorUsing(fn (Post $post): Color|CustomColor|null => $post->category?->swatch())->visibleFor('filePosts')->cardMeta(),
            ColumnGroup::make(__('Publishing'), [
                IconColumn::boolean($post->published)->alignment(Alignment::Center),
                TextColumn::make($post->published_at)->dateTime()->dateTooltip(DateFormat::Since)->sortable()->cardMeta(),
                TextColumn::make($post->expires_on)->date()->toggleableHiddenByDefault(),
                ToggleColumn::make($post->featured)->onIcon(Icon::Pin)->offIcon(Icon::PinOff)->visibleFor('feature')->toggleableHiddenByDefault(),
            ]),
            TextInputColumn::make($post->reading_time)->suffix('min')->visibleFrom(ContainerSize::ThreeXl)->toggleableHiddenByDefault(),
            TextColumn::make($post->submitted_at)->label(__('Submitted'))->since()->sortable()->toggleableHiddenByDefault(),
            TextColumn::make($post->fee)->money('VND')->default(0)->summarize(Sum::make()->label(__('Fees')))->visibleFor('viewFee')->toggleableHiddenByDefault(),
            TextColumn::count($post->comments)->label(__('Comments'))->numeric(0),
            // A post that draws abuse closes its comments from the list.
            CheckboxColumn::make($post->comments_enabled)->label(__('Comments open'))->toggleableHiddenByDefault(),
            // Covers are landscape, as the website crops them.
            ImageColumn::make($post->cover)->alt(__('Cover'))->disk('local')->imageWidth(48)->imageHeight(32)->toggleableHiddenByDefault(),
            TextColumn::make($post->created_at)->label(__('Created'))->dateTime()->sortable()->toggleableHiddenByDefault(),
        ])->filters([
            TernaryFilter::make($post->published),
            TernaryFilter::nullable($post->cover)
                ->placeholder(__('With or without a cover'))
                ->trueLabel(__('With a cover'))
                ->falseLabel(__('Without a cover')),
            SelectFilter::enum($post->stage)->multiple()->placeholder(__('Any stage'))->promoted(),
            // Only a writer signs a post, and the desk plans the freelancers' apart.
            SelectFilter::relationship($post->user->name)
                ->label(__('Author'))
                ->queryUsing(fn (Builder $staff) => $staff->whereIn('role', [Role::Author, Role::Contributor]))
                ->optionLabelUsing(fn (User $writer): string => $writer->role === Role::Contributor ? __(':name (freelance)', ['name' => $writer->name]) : $writer->name),
            SelectFilter::relationship($post->category->name)
                ->label(__('Category'))
                ->preload()
                ->emptyOption()
                ->emptyOptionLabel(__('Uncategorized')),
            QueryFilter::make('mine')->label(__('My posts'))->toggle()->promoted()->queryUsing(fn (Builder $query) => $query->where('user_id', Auth::id())),
            DateFilter::make($post->submitted_at)->label(__('Submitted for review')),
            TernaryFilter::query('has_comments')
                ->label(__('Has comments'))
                ->queryUsing(fn (Builder $query, bool $isAnswered) => $isAnswered ? $query->has('comments') : $query->doesntHave('comments')),
            FormFilter::make('reading_time', ReadingTime::class, fn (Columns $minutes): array => [
                Grid::make()->columnSpanFull()->schema([
                    TextInput::make($minutes->min)->label(__('From'))->integer()->minValue(1)->suffix('min'),
                    TextInput::make($minutes->max)->label(__('To'))->integer()->minValue(1)->suffix('min'),
                ]),
            ])
                ->label(__('Reading time'))
                ->queryUsing(fn (Builder $query, ReadingTime $asked) => $query
                    ->when($asked->min !== null, fn (Builder $query) => $query->where('reading_time', '>=', $asked->min))
                    ->when($asked->max !== null, fn (Builder $query) => $query->where('reading_time', '<=', $asked->max)))
                ->indicatorsUsing(fn (ReadingTime $asked, Columns $minutes): array => [
                    ...($asked->min === null ? [] : [Indicator::make(__('Reads in :minutes min or more', ['minutes' => $asked->min]))->removing($minutes->min)]),
                    ...($asked->max === null ? [] : [Indicator::make(__('Reads in :minutes min or less', ['minutes' => $asked->max]))->removing($minutes->max)]),
                ]),
            // Only verified staff review, found by name or email, as the post's form offers them. Moderators have no staff list to choose from.
            FormFilter::make('review', ReviewWait::class, fn (Columns $wait): array => [
                Grid::make()->columnSpanFull()->schema([
                    Select::relationship($post->reviewer->name)
                        ->label(__('Reviewer'))
                        ->visibleFor('seeReviewers')
                        ->queryUsing(fn (Builder $staff) => $staff->whereNotNull('email_verified_at'))
                        ->searchableColumns($reviewer->name, $reviewer->email),
                    TextInput::make($wait->days)->label(__('For at least'))->integer()->minValue(1)->maxValue(365)->suffix(__('days')),
                ]),
            ])
                ->label(__('Waiting for review'))
                ->queryUsing(fn (Builder $query, ReviewWait $wait) => $query
                    ->where('stage', Stage::InReview)
                    ->when($wait->reviewer_id, fn (Builder $query, int $reviewer) => $query->where('reviewer_id', $reviewer))
                    ->when($wait->days, fn (Builder $query, int $days) => $query->where('submitted_at', '<=', now()->subDays($days)))),
        ])->tabs([
            Tab::make('all')->label(__('All'))->icon(Icon::List)->badgeCount(),
            Tab::make('needs_review')
                ->label(__('No reviewer'))
                ->icon(Icon::ScanEye)
                ->filter($post->stage, Stage::InReview)
                ->filter($post->reviewer_id, null)
                ->badgeCount()
                ->badgeColor(Color::Warning),
            Tab::make('scheduled')
                ->label(__('Scheduled'))
                ->icon(Icon::Clock)
                ->queryUsing(fn (Builder $query) => $query->where('published_at', '>', now()))
                ->badgeCount(),
        ])
            // The editors plan the week with every stage's posts together, and the front page with every section's.
            ->groups([RecordGroup::enum($post->stage)->collapsible(), RecordGroup::relationship($post->category->name)->label(__('Section'))->collapsed()])
            // The planning meeting moves a post from an idea to ready, and a writer hands their own draft to it.
            ->board(Board::enum($post->stage)->canMoveUsing(self::mayMove(...)))
            // An editor finds a post by its text, its address or the subject of an issue that led with it, the most relevant first.
            ->searchPlaceholder(__('Search text, author, slug or ID'))
            ->searchMode(SearchMode::FullText)
            ->searchLanguage('english_unaccent')
            ->searchVector($post->search_vector)
            ->searchable([$post->id, $post->slug, $post->excerpt, $post->content, $post->issues->subject])
            // By stage, then the newest published.
            ->defaultSortBy([Sort::ascending($post->stage), Sort::descending($post->published_at)])
            ->filtersLayout(FiltersLayout::Modal)
            // The six choices in a row where the modal has the room, and the fields that need more of it below.
            ->filtersFormSchema([
                FiltersGrid::make(['published', 'cover', 'stage', 'user', 'category', 'mine'])->columns(['default' => 1, 'sm' => 2, '3xl' => 3, '6xl' => 6]),
                FiltersGrid::make(['submitted_at', 'has_comments', 'reading_time', 'review'])->columns(['default' => 1, '3xl' => 2]),
            ])
            // A board member reads the list, and nothing on it writes.
            ->readOnlyFor('readOnly')
            // "Copy category to selected" reads the selection from a row, for whom no bulk action takes.
            ->selectable()
            ->filtersFormWidth(Width::FourXl)
            ->recordActions([
                Publish::class,
                SubmitForReview::class,
                ActionGroup::make([
                    ActionGroup::make([Feature::class, ChangeAuthor::class, CopyCategoryToSelected::class])->label(__('Editorial')),
                    $this->openOriginal(),
                    EditAction::make(),
                    DeleteAction::make(),
                ]),
            ])
            ->toolbarActions([ExportAction::make(), PublishSelected::class, DeleteBulkAction::make()])
            ->emptyStateActions(SyncPartnerFeed::class);
    }

    /** For the editors' weekly planning and the syndication partners. */
    public function export(Columns $post): Exporter
    {
        return Exporter::make([
            ExportColumn::make($post->canonical_url)->label(__('Original URL')),
            ExportColumn::relationship($post->tags->name)->label(__('Tags'))->separator('; '),
        ]);
    }

    /**
     * The partners' syndicated articles, from the spreadsheet that their feeds export. Each is filed by its original URL, so
     * the same feed again updates the articles.
     */
    public function import(Columns $post): ?Importer
    {
        return Importer::make([
            ImportColumn::make($post->title)->requiredMapping()->example('Async traits land'),
            ImportColumn::make($post->canonical_url)->label(__('Original URL'))->guess('Original URL')->requiredMapping()->example('https://partner.example/async-traits'),
            ImportColumn::make($post->excerpt)->example('What changes for libraries'),
            // A partner's section that the magazine lacks files the article under News.
            ImportColumn::relationship($post->category->name)->label(__('Category'))->guess('Category')->fallback('News')->example('Rust'),
            ImportColumn::make($post->expires_on)
                ->label(__('Licence ends'))
                ->guess('Licence ends')
                // The partners write a date day first.
                ->castUsing(fn (string $day): string => (string) preg_replace('~^(\d{1,2})/(\d{1,2})/(\d{4})$~', '$3-$2-$1', $day))
                ->example('31/12/2026'),
        ])->resolveRecord($post->canonical_url);
    }

    public function indexHeaderActions(): array
    {
        return [
            SyncPartnerFeed::class,
            ImportAction::make(),
            UrlAction::make('Tags')->label(__('Tags'))->url('tags')->visibleFor('viewAny', Tag::class),
        ];
    }

    public function headerWidgets(): array
    {
        return [PostsPerWeek::make()->on(Page::Index)];
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::view(), SubNavigationPage::edit(), SubNavigationPage::relation(PostComments::class), SubNavigationPage::relation(PostTags::class), SubNavigationPage::page(SeoPreviewPage::class)];
    }

    public function relationManagers(): array
    {
        return [PostIssues::class];
    }

    public function editHeaderActions(Columns $post): array
    {
        return [Publish::class, ChangeAuthor::class, $this->openOriginal(), DeleteAction::make()];
    }

    private static function mayMove(Post $post, Stage $to): Response
    {
        $user = Auth::user();

        return match (true) {
            $user instanceof User && $user->role->isWriter() => $to === Stage::Ready
                ? Response::deny(__("The editors review a post before it's ready."))
                : Gate::inspect('submitForReview', $post),
            $to === Stage::Ready && blank($post->excerpt) => Response::deny(__('A ready post needs an excerpt.')),
            default => Response::allow(),
        };
    }

    public function viewHeaderActions(Columns $post): array
    {
        return [
            Publish::class,
            ChangeAuthor::class,
            $this->openOriginal(),
            $this->preview(),
            // As when a reader sends their comment by email and a moderator files it.
            UrlAction::make('Add comment')
                ->label(__('Add comment'))
                ->urlUsing(fn (Post $post): string => CommentResource::createUrl(['fill' => ['post_id' => $post->id]]))
                ->visibleFor('create', Comment::class),
        ];
    }

    /** A syndicated post keeps the address where it first ran. */
    private function openOriginal(): UrlAction
    {
        return UrlAction::make('Open original')->label(__('Open original'))
            ->icon(Icon::ExternalLink)
            ->urlUsing(fn (Post $post): ?string => $post->canonical_url)
            ->openUrlInNewTab();
    }

    /** Whoever was interviewed checks their quotes with it, for a day. */
    private function preview(): UrlAction
    {
        return UrlAction::make('Preview')->label(__('Preview'))
            ->icon(Icon::Eye)
            ->urlUsing(fn (Post $post): string => URL::temporarySignedRoute('posts.preview', now()->addDay(), ['post' => $post]))
            ->openUrlInNewTab();
    }

    /** Readers read about 200 words a minute, which estimates the time that no editor set. */
    public function mutateBeforeFill(Model $post, array $attributes): array
    {
        $minutes = max(1, (int) ceil(self::words($post) / 200));

        return [...$attributes, 'reading_time' => $attributes['reading_time'] ?? $minutes];
    }

    /** A new post's author is the staff member who creates it. */
    public function mutateBeforeCreate(array $attributes): array
    {
        return [...$this->published($attributes), 'user_id' => Auth::id()];
    }

    public function mutateBeforeSave(Model $post, array $attributes): array
    {
        return $this->published($attributes + ['published' => $post->published, 'published_at' => $post->published_at]);
    }

    /** Whoever saves a live post reads that the readers see it at once. */
    public function savedNotification(Model $post, Notification $notification): Notification
    {
        return Notification::make(__('Post saved'))
            ->status(Status::Success)
            ->body($post->published ? __(':title is live: readers see this version now.', ['title' => $post->title]) : $post->title)
            ->actions([NotificationAction::make(__('View'))->url(self::viewUrl($post))]);
    }

    public function beforeCreate(Model $post): void
    {
        $user = Auth::user();
        if ($user instanceof User && $user->role->isWriter()) {
            $user->refuseAnotherDraft();
        }
    }

    public function beforeSave(Model $post): void
    {
        $user = Auth::user();
        abort_if($user instanceof User && $user->role->isWriter() && $post->getOriginal('published') === true, 409, __('An editor changes a post once it\'s published.'));
    }

    /** It leads to the page where the post's writer and its reviewer work on it. */
    public static function about(Post $post, Notification $notification, NotificationAction ...$more): Notification
    {
        $open = NotificationAction::make(fn (): string => __('Open the post'))->url(self::editUrl($post))->markAsRead();

        return $notification->body($post->title)->actions([$open, ...array_values($more)]);
    }

    private static function words(Post $post): int
    {
        // A tag ends a word.
        return count(preg_split('/\s+/u', (string) preg_replace('/<[^>]*>/', ' ', (string) $post->content), flags: PREG_SPLIT_NO_EMPTY) ?: []);
    }

    /** @return array<string> */
    private function subcategories(string $category): array
    {
        $children = Category::query()
            ->where('publication_id', app(CurrentTenant::class)->get()?->getKey())
            ->where('parent_id', $category)
            ->orderBy('name')
            ->get();

        return Arr::mapWithKeys($children->all(), fn (Category $child): array => [$child->id => $child->name]);
    }

    /**
     * A post that an editor publishes without a date goes out now.
     *
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    private function published(array $attributes): array
    {
        return ($attributes['published'] ?? false) === true ? [...$attributes, 'published_at' => $attributes['published_at'] ?? now()] : $attributes;
    }
}
