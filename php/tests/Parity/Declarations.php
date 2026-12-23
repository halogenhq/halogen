<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\ActionGroup;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\Item;
use Halogen\Action\UrlAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Checkbox;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\ActionSize;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\CustomColor;
use Halogen\Schema\Derive;
use Halogen\Schema\DropdownPlacement;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\Icon;
use Halogen\Schema\IconPosition;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\Operation;
use Halogen\Schema\RecordActionsPosition;
use Halogen\Schema\Width;
use Halogen\Table\Column as TableColumn;
use Halogen\Table\DateFilter;
use Halogen\Table\Filter;
use Halogen\Table\IconColumn;
use Halogen\Table\ImageColumn;
use Halogen\Table\QueryFilter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Tests\Parity\Actions\Archive;
use Halogen\Tests\Parity\Actions\ArchiveSelected;
use Halogen\Tests\Parity\Actions\DraftSelected;
use Halogen\Tests\Parity\Actions\Duplicate;
use Halogen\Tests\Parity\Actions\Feature;
use Halogen\Tests\Parity\Actions\FeatureSelected;
use Halogen\Tests\Parity\Actions\HandOver;
use Halogen\Tests\Parity\Actions\Pin;
use Halogen\Tests\Parity\Actions\Publish;
use Halogen\Tests\Parity\Actions\PublishSelected;
use Halogen\Tests\Parity\Actions\Unpublish;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Date;

use function Halogen\Form\field;

/** What PHP's builders say for each corpus file, one declaration for each of its cases and in their order. */
final class Declarations
{
    /** @return array<string, list<Form>> */
    public static function forms(): array
    {
        $post = new Columns(Post::class);
        $user = new Columns(User::class);

        return [
            'text-input' => [
                Form::make([
                    TextInput::make($post->title)->required()->maxLength(120)->placeholder('A headline')
                        ->helperText('Shown in lists and feeds.')->hint('Keep it short')->hintIcon(Icon::Info)->autofocus(),
                ]),
                Form::make([
                    TextInput::make($user->email)->email()->unique(),
                    TextInput::make($user->phone)->tel()->nullable(),
                    TextInput::make($user->website)->url()->nullable(),
                ]),
                Form::make([
                    TextInput::make($user->password)->password()->revealable()->requiredOn(Operation::Create),
                ]),
                Form::make([
                    TextInput::make($post->fee)->nullable()->minValue(0)->maxValue(10_000)->step(0.5)->prefix('$')->suffix('USD'),
                    TextInput::make($post->reading_time)->nullable()->minValue(1)->suffix('min'),
                ]),
                Form::make([
                    TextInput::make($post->slug)->prefixIcon(Icon::Link)->suffixIcon(Icon::Globe),
                ]),
                Form::make([
                    TextInput::make($post->slug)->readOnly(),
                    TextInput::make($post->title)->disabledOn(Operation::Edit),
                    TextInput::make($post->excerpt)->nullable()->hiddenLabel(),
                    TextInput::make($post->keywords)->nullable()->hiddenOn(Operation::Edit),
                ]),
                Form::make([
                    Toggle::make($post->published),
                    TextInput::make($post->slug)->visibleWhen(field($post->published)->isTrue())->requiredWhen(field($post->status)->eq('published')),
                    TextInput::make($post->keywords)->nullable()->hiddenWhen(field($post->status)->isIn(['draft', 'archived'])),
                    TextInput::make($post->excerpt)->nullable()->disabledWhen(field($post->title)->blank()),
                ]),
                Form::make([
                    TextInput::make($post->title)->columnSpanFull(),
                    TextInput::make($post->slug)->columnSpan(2)->columnStart(['default' => 1, 'xl' => 2])->columnOrder(['default' => 0, 'xl' => -1]),
                ])->columns(['default' => 1, 'md' => 2, 'xl' => 3]),
                Form::make([
                    TextInput::make($post->title),
                ]),
                Form::make([
                    TextInput::make($post->title)->required()->helperText('Shown in lists and feeds.'),
                    TextInput::make($post->slug),
                ]),
            ],
            'textarea' => [
                Form::make([
                    Textarea::make($post->excerpt)->nullable()->rows(3)->maxLength(300),
                    Textarea::make($post->keywords)->nullable()->autosize()->default('rust, ops'),
                ]),
            ],
            'toggle' => [
                Form::make([
                    Toggle::make($post->published)->default(true)->onIcon(Icon::Eye)->offIcon(Icon::EyeOff)->onColor(Color::Success)->offColor(Color::Danger),
                    Toggle::make($post->sponsored)->withoutInline(),
                ]),
            ],
            'checkbox' => [
                Form::make([
                    Checkbox::make($post->published)->default(true),
                    Checkbox::make($post->sponsored)->label('I disclose the sponsor')->accepted(),
                    Checkbox::make($post->featured)->label('Leave it off the front page')->declined(),
                ]),
            ],
            'date-time-picker' => [
                Form::make([
                    DateTimePicker::make($post->published_at)->withoutSeconds()->timezone('Europe/Paris')->prefixIcon(Icon::Calendar),
                    DateTimePicker::make($post->embargo_on)->minDate(Date::create(2026))->maxDate(Date::create(2026, 12, 31))->suffixIcon(Icon::Clock),
                    DateTimePicker::make($post->created_at)->disabled(),
                ]),
            ],
            'hidden' => [
                Form::make([
                    Hidden::make($post->author_id)->default(3),
                    TextInput::make($post->title),
                ]),
            ],
            'field-state' => [
                Form::make([
                    TextInput::make($post->title),
                    TextInput::make($post->category)->nullable(),
                    TextInput::make($post->slug)->deriveFrom($post->title, Derive::Uppercase),
                    TextInput::make($post->excerpt)->nullable()->deriveFrom($post->title, Derive::Trim),
                    TextInput::make($post->keywords)->nullable()->deriveFromTemplate('{} | {}', $post->title, $post->category),
                ]),
                Form::make([
                    Toggle::make($post->published),
                    TextInput::make($post->slug)->visibleWhen(field($post->published)->isTrue())->dehydratedWhenHidden(),
                ]),
            ],
        ];
    }

    /** @return array<string, list<resource<Post>>> */
    public static function resources(): array
    {
        return [
            'record-actions' => [
                self::rows(ViewAction::make(), EditAction::make(), DeleteAction::make()),
                self::rows(DeleteAction::make()),
                self::rows(ViewAction::make()->inModal()),
                self::rows(Feature::class, Pin::class, Archive::class, UrlAction::make('View on the blog')->url('/blog/1')->openUrlInNewTab()),
                self::rows(Publish::class),
                self::rows(HandOver::class),
                self::rows(ActionGroup::make([Unpublish::class, Duplicate::class, UrlAction::make('Preview')->url('/preview/1')])),
            ],
            'toolbar-actions' => [
                self::toolbar(PublishSelected::class, DeleteBulkAction::make()),
                self::toolbar(ActionGroup::make([ArchiveSelected::class, FeatureSelected::class])),
            ],
            'optimistic-actions' => [
                self::toolbar(DraftSelected::class),
            ],
            'action-presentation' => [
                self::rows(
                    Feature::using(fn (Definition $action): Definition => $action->badge()->color(Color::Info)),
                    Pin::using(fn (Definition $action): Definition => $action->outlined()->size(ActionSize::Lg)->iconPosition(IconPosition::After)),
                    Archive::using(fn (Definition $action): Definition => $action->button()->labeledFrom(ContainerSize::Lg)),
                    Duplicate::using(fn (Definition $action): Definition => $action->countBadge(new NavigationBadge(color: Color::Warning, label: '3'))),
                ),
                self::rows(ActionGroup::make([
                    Duplicate::class,
                    ActionGroup::make([Unpublish::class])->label('Danger zone'),
                ])->dropdownPlacement(DropdownPlacement::TopStart)->maxHeight(240)),
                self::rows(ActionGroup::make([Pin::class, Archive::class])->buttonGroup()),
            ],
            'text-column' => [
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title)->sortable()->searchable()->description($post->excerpt)->lineClamp(2),
                    TextColumn::make($post->status)->badge()->colors(['draft' => Color::Gray, 'published' => Color::Success])->labels(['published' => 'Live']),
                    TextColumn::make($post->published_at)->dateTime()->sortable()->placeholder('Not yet'),
                    TextColumn::make($post->created_at)->since(),
                    TextColumn::make($post->embargo_on)->date(),
                    TextColumn::make($post->fee)->money('USD'),
                    TextColumn::make($post->reading_time)->numeric(0)->suffix(' min'),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->tags)->list()->limitList(1),
                    TextColumn::make($post->slug)->limit(20)->copyable()->color(Color::Primary)->icon(Icon::Link)->tooltip("The post's URL"),
                    TextColumn::make($post->status)->prefix('Status: ')->default('draft'),
                    TextColumn::computed('words', fn (Post $post): int => str_word_count($post->title))->numeric(0),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::relationship($post->author->name)->sortable()->searchable(),
                    TextColumn::count($post->author)->label('Authors'),
                    TextColumn::sum($post->author->id)->label('Author ids'),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title)->toggleable()->width('40%'),
                    TextColumn::make($post->slug)->toggleableHiddenByDefault(),
                    TextColumn::make($post->status)->visibleFrom(ContainerSize::ThreeXl)->headerTooltip('Where the post is in its review'),
                ]),
            ],
            'column-details' => [
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->id)->label('ID'),
                    TextColumn::make($post->title),
                    TextColumn::make($post->featured),
                    IconColumn::exists($post->author)->label('Credited'),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title),
                    TextColumn::make($post->status)->headerTooltip('Where the post is in its review'),
                ]),
            ],
            'image-column' => [
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title),
                    ImageColumn::make($post->cover)->alt('Cover')->circular()->imageHeight(40),
                    ImageColumn::make($post->gallery)->decorative()->stacked()->limit(2),
                ]),
            ],
            'custom-colors' => [
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title)->color(new CustomColor('teal')),
                    TextColumn::make($post->status)->badge()->colors(['draft' => Color::Gray, 'published' => new CustomColor('teal')]),
                    IconColumn::boolean($post->featured)->trueIcon(Icon::Star)->trueColor(new CustomColor('teal')),
                ]),
            ],
            'cell-links' => [
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title),
                    TextColumn::make($post->status)->urlUsing(fn (Post $post): string => "https://status.example.com/{$post->status}")->openUrlInNewTab(),
                ]),
            ],
            'table-chrome' => [
                self::chrome(RecordActionsPosition::BeforeCells),
                self::chrome(RecordActionsPosition::BeforeColumns),
            ],
            'filters' => [
                self::filters(fn (Columns $post): array => [
                    TernaryFilter::nullable($post->published_at)->name('published')->label('Published')->placeholder('Any')->trueLabel('Published')->falseLabel('Drafts'),
                    self::stages($post)->default('draft'),
                    DateFilter::make($post->published_at),
                    QueryFilter::make('long_reads')->toggle()->queryUsing(fn (Builder $query) => $query->where('reading_time', '>', 10)),
                ], fn (Table $table): Table => $table->filtersLayout(FiltersLayout::AboveContent)),
                self::filters(fn (Columns $post): array => [
                    SelectFilter::relationship($post->author->name)->searchable()->preload()->emptyOption()->emptyOptionLabel('Nobody'),
                    TernaryFilter::make($post->featured)->default(true),
                ]),
                self::filters(fn (Columns $post): array => [
                    SelectFilter::query('topics')->multiple()->placeholder('Any topic')
                        ->searchResultsUsing(fn (string $search): array => [$search => $search])
                        ->optionLabelsUsing(fn (array $topics): array => array_combine($topics, $topics))
                        ->queryUsing(fn (Builder $query, array $topics) => $query->whereIn('category', $topics)),
                ]),
            ],
            'filter-layouts' => [
                self::filters(
                    fn (Columns $post): array => [self::stages($post), DateFilter::make($post->published_at)->time()],
                    fn (Table $table): Table => $table->filtersLayout(FiltersLayout::AboveContent)->filtersFormColumns(['default' => 1, 'md' => 2, '2xl' => 3]),
                ),
                self::filters(
                    fn (Columns $post): array => [self::stages($post), DateFilter::make($post->published_at)->time()],
                    fn (Table $table): Table => $table->filtersFormColumns(['default' => 1, 'md' => 2])->filtersFormWidth(Width::Lg),
                ),
            ],
            'icon-column' => [
                self::list(fn (Columns $post): Table => Table::make([
                    TextColumn::make($post->title),
                    IconColumn::boolean($post->published)->sortable(),
                    IconColumn::boolean($post->featured)->trueIcon(Icon::Star)->falseColor(Color::Gray),
                    IconColumn::make($post->status)->icons(['draft' => Icon::Pencil, 'published' => Icon::Check])->colors(['published' => Color::Success]),
                ])->recordActions([])->toolbarActions([])),
            ],
            'icon-column-labels' => [
                self::list(fn (Columns $post): Table => Table::make([
                    TextColumn::make($post->title),
                    IconColumn::boolean($post->published)->labels([true => 'Live', false => 'Not live']),
                    IconColumn::make($post->status)
                        ->icons(['draft' => Icon::Pencil, 'published' => Icon::Check])
                        ->labels(['draft' => 'Draft', 'published' => 'Published'])
                        ->iconOnly(),
                ])->recordActions([])->toolbarActions([])),
            ],
        ];
    }

    /**
     * @param  Item|class-string<Action<*, *>>  ...$actions
     * @return resource<Post>
     */
    private static function rows(Item|string ...$actions): Resource
    {
        return self::list(fn (Columns $post): Table => Table::make([TextColumn::make($post->title)])->recordActions(array_values($actions))->toolbarActions([]));
    }

    /**
     * @param  Item|class-string<BulkAction<*, *>>  ...$actions
     * @return resource<Post>
     */
    private static function toolbar(Item|string ...$actions): Resource
    {
        return self::list(fn (Columns $post): Table => Table::make([TextColumn::make($post->title)])->recordActions([])->toolbarActions(array_values($actions)));
    }

    /**
     * @param  Closure(Columns<Post>): list<TableColumn>  $columns
     * @return resource<Post>
     */
    private static function columns(Closure $columns): Resource
    {
        return self::list(fn (Columns $post): Table => Table::make($columns($post))->recordActions([])->toolbarActions([]));
    }

    /**
     * @param  Closure(Columns<Post>): list<Filter>  $filters
     * @param  (Closure(Table): Table)|null  $laidOut
     * @return resource<Post>
     */
    private static function filters(Closure $filters, ?Closure $laidOut = null): Resource
    {
        $laidOut ??= fn (Table $table): Table => $table;

        return self::list(fn (Columns $post): Table => $laidOut(Table::make([TextColumn::make($post->title)])->filters($filters($post))->recordActions([])->toolbarActions([])));
    }

    /** @param Columns<Post> $post */
    private static function stages(Columns $post): SelectFilter
    {
        return SelectFilter::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published'])->multiple();
    }

    /** @return resource<Post> */
    private static function chrome(RecordActionsPosition $position): Resource
    {
        return self::list(fn (Columns $post): Table => Table::make([TextColumn::make($post->title), TextColumn::make($post->status)])
            ->recordActions([EditAction::make()])
            ->recordActionsPosition($position));
    }

    /**
     * @param  Closure(Columns<Post>): Table  $table
     * @return resource<Post>
     */
    private static function list(Closure $table): Resource
    {
        return new /** @extends \Halogen\Resource<Post> */ class($table) extends Resource
        {
            protected string $model = Post::class;

            /** @param Closure(Columns<Post>): Table $build */
            public function __construct(private readonly Closure $build) {}

            public function form(Columns $post): Form
            {
                return Form::make([]);
            }

            public function table(Columns $post): Table
            {
                return ($this->build)($post);
            }
        };
    }
}
