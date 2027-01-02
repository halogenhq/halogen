<?php

declare(strict_types=1);

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\DetachAction;
use Halogen\Action\EditAction;
use Halogen\Action\Key;
use Halogen\Action\KeyBinding;
use Halogen\Action\Page;
use Halogen\Action\ReplicateAction;
use Halogen\Action\RevealedValues;
use Halogen\Action\RowPatch;
use Halogen\Action\SaveSectionAction;
use Halogen\Action\UrlAction;
use Halogen\Action\ViewAction;
use Halogen\Declarations;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Entries\Infolist;
use Halogen\Entries\KeyValueEntry;
use Halogen\Entries\ProgressEntry;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\SparklineEntry;
use Halogen\Entries\TableColumn;
use Halogen\Entries\TextEntry;
use Halogen\Form\Builder as BlockBuilder;
use Halogen\Form\BuilderBlock;
use Halogen\Form\Callout;
use Halogen\Form\CheckboxList;
use Halogen\Form\ColorPicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Fieldset;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\Group;
use Halogen\Form\IconPicker;
use Halogen\Form\Image;
use Halogen\Form\MorphToSelect;
use Halogen\Form\MorphType;
use Halogen\Form\OneTimeCodeInput;
use Halogen\Form\PhoneInput;
use Halogen\Form\Radio;
use Halogen\Form\Repeater;
use Halogen\Form\RichEditor;
use Halogen\Form\SaveButton;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\Slider;
use Halogen\Form\Step;
use Halogen\Form\Tab;
use Halogen\Form\Tabs;
use Halogen\Form\TagsInput;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\Toggle;
use Halogen\Form\ToggleButtons;
use Halogen\Form\TreeSelect;
use Halogen\Form\Wizard;
use Halogen\HookNames;
use Halogen\InvalidDeclarations;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Notification;
use Halogen\Panel;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Table\ColorColumn;
use Halogen\Table\DateFilter;
use Halogen\Table\Lens;
use Halogen\Table\SelectColumn;
use Halogen\Table\Tab as ListTab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\ToggleColumn;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Admin;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Agenda;
use Halogen\Tests\Fixtures\Agenda\Talk;
use Halogen\Tests\Fixtures\Desk;
use Halogen\Tests\Fixtures\Desk\Byline;
use Halogen\Tests\Fixtures\Desk\LatestStories;
use Halogen\Tests\Fixtures\Desk\StoryTrend;
use Halogen\Tests\Fixtures\Faults;
use Halogen\Tests\Fixtures\Faults\LedgerResource;
use Halogen\Tests\Fixtures\Festival;
use Halogen\Tests\Fixtures\Marina;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Meetup;
use Halogen\Tests\Fixtures\Models\Member;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\Status;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\Fixtures\Newsroom\TagResource;
use Halogen\Tests\Fixtures\Newsroom\Venue;
use Halogen\Tests\Fixtures\Portal\Customer;
use Halogen\Tests\Fixtures\Vault\Keeper;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Parity\Actions\ShortenTitle;
use Halogen\Tests\TestCase;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\Pivot;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Str;

use function Halogen\Form\field;
use function Halogen\Form\outerField;

uses(TestCase::class);

// The policies of the fixtures take users of several classes.
beforeEach(fn () => config()->set('auth.providers.users.model'));

/**
 * @param  Closure(Declarations): void  $check
 * @return list<string>
 */
function problems(Closure $check): array
{
    try {
        $check(app(Declarations::class));
    } catch (InvalidDeclarations $invalid) {
        return array_map(
            fn (string $problem) => str_replace(['Halogen\Tests\Fixtures\Models\\', 'Halogen\Tests\Fixtures\Policies\\', Faults\PostResource::class.'::'], '', $problem),
            $invalid->problems,
        );
    }

    return [];
}

it('passes a resource whose columns the models and the tables hold', function () {
    expect(problems(fn (Declarations $declarations) => $declarations->checkWithSchema([new Admin\PostResource, new Admin\UserResource])))->toBe([]);
});

it('lists every problem that the models show in PHP, with no query', function () {
    DB::enableQueryLog();

    expect(problems(fn (Declarations $declarations) => $declarations->check([new Faults\PostResource])))->toBe([
        'form(): TextInput [settings] takes text or a number, and the column holds JSON. Take another column, or cast it in the model.',
        'form(): Select [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'form(): Select [author.nmae]: the panel has no resource of User, whose query and policy say which records it offers. Create one with `php artisan make:halogen-resource Halogen/Tests/Fixtures/Models/User`.',
        'form(): two fields write [title] on one page. Keep one, or hide one there.',
        'form(): a field writes [title], which counts the saves for the version check. Show it in the infolist or the table instead.',
        'table(): TextColumn [writer.name]: Post declares no relation writer(). A relation is a method with its return type, such as BelongsTo.',
        'table(): TextColumn [fee] asks for the ability [viewFees], which PostPolicy lacks. Add the method.',
        'table(): IconColumn [published_at] takes a boolean, and the column holds a date. Take another column, or cast it in the model.',
        "table(): TextColumn [comments.body] can't be sortable(), since comments() is a HasMany.",
        'table(): SelectFilter [title] needs a column that the model casts to a backed enum.',
        'table(): SelectFilter [title] has no options.',
        'table(): SelectFilter [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'table(): SelectFilter [author.password]: the panel has no resource of User, whose query and policy say which records it offers. Create one with `php artisan make:halogen-resource Halogen/Tests/Fixtures/Models/User`.',
        'table(): SelectFilter [author.password] would tell what User hides. Name another column, or take it off `$hidden`.',
        "table(): SelectFilter [author.password] can't have an emptyOption() with multiple().",
        'table(): SelectFilter [status] offers no live for its default().',
        'table(): two filters are [title]. Give one a name() of its own.',
        'table(): two filters are [heading]. Give one a name() of its own.',
    ])->and(DB::getQueryLog())->toBe([]);
});

it('lists the columns that the tables lack too', function () {
    expect(problems(fn (Declarations $declarations) => $declarations->checkWithSchema([new Faults\PostResource])))->toBe([
        'version(): [title] takes a number, and the column holds text. Take another column, or cast it in the model.',
        'form(): TextInput [titel]: the table [posts] has no column [titel]. Did you mean [title]?',
        'form(): TextInput [settings] takes text or a number, and the column holds JSON. Take another column, or cast it in the model.',
        'form(): Toggle [title] takes a boolean, and the column holds text. Take another column, or cast it in the model.',
        'form(): Select [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'form(): Select [author.nmae]: the panel has no resource of User, whose query and policy say which records it offers. Create one with `php artisan make:halogen-resource Halogen/Tests/Fixtures/Models/User`.',
        'form(): Select [author.nmae]: the table [users] has no column [nmae]. Did you mean [name]?',
        'form(): TextInput [exists]: the table [posts] has no column [exists].',
        'form(): TextInput [sub_title]: the table [posts] has no column [sub_title].',
        'form(): two fields write [title] on one page. Keep one, or hide one there.',
        'form(): a field writes [title], which counts the saves for the version check. Show it in the infolist or the table instead.',
        'table(): TextColumn [comments_count]: the table [posts] has no column [comments_count].',
        'table(): TextColumn [writer.name]: Post declares no relation writer(). A relation is a method with its return type, such as BelongsTo.',
        'table(): TextColumn [fee] asks for the ability [viewFees], which PostPolicy lacks. Add the method.',
        'table(): IconColumn [published_at] takes a boolean, and the column holds a date. Take another column, or cast it in the model.',
        "table(): TextColumn [comments.body] can't be sortable(), since comments() is a HasMany.",
        'table(): TernaryFilter [title] takes a boolean, and the column holds text. Take another column, or cast it in the model.',
        'table(): SelectFilter [title] needs a column that the model casts to a backed enum.',
        'table(): SelectFilter [title] has no options.',
        'table(): SelectFilter [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'table(): SelectFilter [author.password]: the panel has no resource of User, whose query and policy say which records it offers. Create one with `php artisan make:halogen-resource Halogen/Tests/Fixtures/Models/User`.',
        'table(): SelectFilter [author.password] would tell what User hides. Name another column, or take it off `$hidden`.',
        "table(): SelectFilter [author.password] can't have an emptyOption() with multiple().",
        'table(): SelectFilter [status] offers no live for its default().',
        'table(): two filters are [title]. Give one a name() of its own.',
        'table(): two filters are [heading]. Give one a name() of its own.',
        'table(): defaultSort() [rank]: the table [posts] has no column [rank].',
    ]);
});

it('asks the policy for the abilities of a filter, a tab and a lens, which run on no record', function () {
    $audited = new /** @extends Halogen\Resource<User> */ class extends Resource
    {
        protected string $model = User::class;

        public function form(Columns $user): Form
        {
            return Form::make([]);
        }

        public function table(Columns $user): Table
        {
            return Table::make([TextColumn::make($user->name)])
                ->filters([DateFilter::make($user->created_at)->visibleFor('sing')])
                ->tabs([ListTab::make('all')->visibleFor('update')]);
        }

        public function lenses(Columns $user): array
        {
            return [Lens::make('recent')->table(fn (): Table => Table::make([TextColumn::make($user->name)]))->visibleFor('sing')];
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->check([$audited, $audited->through($audited->resolveLenses()[0])]));

    expect(array_map(fn (string $problem): string => str_replace($audited::class, 'It', $problem), $problems))->toBe([
        'It::table(): DateFilter [created_at] asks for the ability [sing], which UserPolicy lacks. Add the method.',
        'It::table(): the tab [all] runs on no record, and UserPolicy::update() takes one. Drop its record, or ask for another ability.',
        "It's recent lens asks for the ability [sing], which UserPolicy lacks. Add the method.",
    ]);
});

describe('a related record on another connection', function () {
    beforeEach(fn () => config(['database.connections.embassy' => ['database' => '/srv/embassy.sqlite'] + config()->array('database.connections.sqlite')]));

    it('takes no part in the query of the list', function () {
        $of = Faults\DispatchResource::class.'::table(): ';
        $is = ' is read in one query with the records, and '.Faults\Envoy::class.' is on the connection [embassy], another database. The list may show it, but not sort, search or filter by it.';
        $refused = array_filter(problems(fn (Declarations $declarations) => $declarations->check([new Faults\DispatchResource])), fn (string $problem): bool => str_ends_with($problem, $is));
        expect(array_map(fn (string $problem): string => str_replace([$of, $is], '', $problem), array_values($refused)))->toBe([
            'TextColumn [envoy.name]',
            'TextColumn [byline]: sortableBy() [envoy.name]',
            'QueryBuilder [builder]: the constraint [envoy]',
            'searchable() [envoy.name]',
            'the group [envoy__name] [envoy.name]',
            Faults\DispatchResource::class.'::globalSearch() [envoy.name]',
        ]);
    });

    it('shows, and sorts where the connections share a database', function () {
        $problems = fn (): array => array_filter(problems(fn (Declarations $declarations) => $declarations->check([new Faults\DispatchResource])), fn (string $problem): bool => str_contains($problem, 'another database'));
        Faults\DispatchResource::$asksEnvoys = false;
        expect($problems())->toBe([]);

        Faults\DispatchResource::$asksEnvoys = true;
        DB::purge('embassy');
        config(['database.connections.embassy' => config('database.connections.'.config()->string('database.default'))]);
        expect($problems())->toBe([]);
    })->after(fn () => Faults\DispatchResource::$asksEnvoys = true);
});

it('lists what contradicts in a list', function () {
    $of = Faults\ArchiveResource::class.'::';
    expect(array_map(fn (string $problem): string => str_replace($of, '', $problem), problems(fn (Declarations $declarations) => $declarations->checkWithSchema([new Faults\ArchiveResource]))))->toBe([
        'autosave() needs a second at least.',
        'table(): TextColumn [settings] takes text or a number or a boolean or a date, and the column holds JSON. Take another column, or cast it in the model.',
        'table(): TextColumn [title] takes JSON, and the column holds text. Take another column, or cast it in the model.',
        'table(): TextColumn [title] has a sortableBy() or a searchableBy(), which only a computed column takes.',
        'table(): TextColumn [title] has openUrlInNewTab() without a URL: call urlUsing().',
        'table(): TextColumn [title]: description() [summary]: the table [posts] has no column [summary].',
        'table(): TextColumn [author_sum_name] takes a number, and the column holds text. Take another column, or cast it in the model.',
        'table(): TextColumn [author_avg_password] takes a number, and the column holds text. Take another column, or cast it in the model.',
        'table(): TextColumn [author_avg_password] would tell what User hides. Name another column, or take it off `$hidden`.',
        "table(): TextColumn [author_avg_password] can't be searchable(), since the database computes it.",
        "table(): TextColumn [byline] can't be sortable(), since PHP computes it. Name the columns that order it with sortableBy().",
        "table(): TextColumn [byline] can't be searchable(), since PHP computes it. Name the columns to look in with searchableBy().",
        "table(): TextColumn [byline]: sortableBy() [comments.id] can't order the list, since comments() is a HasMany.",
        'table(): TextColumn [byline]: searchableBy() [author.password] would tell what User hides. Name another column, or take it off `$hidden`.',
        "table(): IconColumn [comments_exists] can't be sortable(), since it only tells whether there are related records. Sort by a count of them.",
        'table(): ImageColumn [fee] takes text or JSON, and the column holds a number. Take another column, or cast it in the model.',
        'table(): ImageColumn [fee] has images without a text: call alt(), or decorative() where the page says what they show.',
        'table(): ImageColumn [id] takes JSON, and the column holds a number. Take another column, or cast it in the model.',
        'table(): ImageColumn [id] has images with a text that are decorative() too. Keep one.',
        'table(): ImageColumn [id] has a size or a limit() under one.',
        'table(): ImageColumn [id] links images that are decorative(), and a link needs a name: call alt() in its place.',
        'table(): ImageColumn [photos] loads images with URLs of their own, which no disk() holds: leave out disk(), visibility() and openable().',
        'table(): ImageColumn [photos] has images that open over the page and link to a URL: drop openable() or urlUsing().',
        'table(): DateFilter [title] takes a date, and the column holds text. Take another column, or cast it in the model.',
        'table(): DateFilter [joined] has no query to keep: call queryUsing().',
        'table(): DateFilter [published_at] keeps a column, so its queryUsing() never runs. Make it with query().',
        'table(): QueryFilter [mine] has no query to keep: call queryUsing().',
        'table(): TernaryFilter [long] has no query to keep: call queryUsing().',
        'table(): TernaryFilter [featured] keeps a column, so its queryUsing() never runs. Make it with query().',
        'table(): SelectFilter [section] has no query to keep: call queryUsing().',
        'table(): SelectFilter [section] needs both searchResultsUsing() and optionLabelsUsing().',
        "table(): SelectFilter [section] can't have an emptyOption(), which keeps the records whose column holds nothing.",
        'table(): SelectFilter [status] has no options.',
        'table(): SelectFilter [status] keeps a column, so its queryUsing() never runs. Make it with query().',
        'table(): SelectFilter [status] needs both searchResultsUsing() and optionLabelsUsing().',
        'table(): two columns are [byline].',
        'table(): paginated() needs a size of one record at least.',
        'table(): a page of 5000 records is more than the 1000 that a selection takes. Lower it, or raise maxSelectableRecords().',
        'table(): poll() needs a second at least.',
        'table(): two tabs are named [live]: give each its own.',
        'table(): defaultTab() [drafts] is none of the tabs.',
        'table(): searchable() [author.nickname]: the table [users] has no column [nickname].',
        'table(): searchable() [author.password] would tell what User hides. Name another column, or take it off `$hidden`.',
        'table(): the tab [live] [stage]: the table [posts] has no column [stage].',
        "table(): [author_sum_name] can't sort a list that pages by cursor, which orders by its own columns and those of a BelongsTo.",
        "table(): [comments_count] can't sort a list that pages by cursor, which orders by its own columns and those of a BelongsTo.",
        "table(): [comments_exists] can't sort a list that pages by cursor, which orders by its own columns and those of a BelongsTo.",
        "table(): [published_at] may hold null, which a list that pages by cursor can't sort by.",
    ]);
});

it('refuses a reorder hook of a list that keeps no order', function (array $resources, array $problems) {
    /** @var list<Halogen\Resource<*>> $resources */
    expect(array_map(fn (string $problem): string => Str::after($problem, ' has '), problems(fn (Declarations $declarations) => $declarations->check($resources))))->toBe($problems);
})->with(function (): iterable {
    $refusal = 'a reorder hook, but its table isn\'t reorderable: make it reorderable(), or drop beforeReorder() and afterReorder().';
    yield 'before' => [[new class extends Faults\ShelfResource
    {
        public function beforeReorder(array $records): void {}
    }], [$refusal]];
    yield 'after' => [[new class extends Faults\ShelfResource
    {
        public function afterReorder(array $records): void {}
    }], [$refusal]];
    $ordered = new class extends Faults\AuditedResource
    {
        public function table(Columns $course): Table
        {
            return parent::table($course)->defaultSort($course->position)->withoutPagination()->reorderable($course->position);
        }

        public function beforeReorder(array $records): void {}
    };
    $lens = Lens::make('latest')->table(fn (): Table => Table::make([TextColumn::make((new Columns(Course::class))->title)]));
    yield 'of a list that keeps one, beside a lens that does not' => [[$ordered, $ordered->through($lens)], []];
    yield 'that a parent shares' => [[new class extends Faults\AuditedResource {}], []];
    yield 'none' => [[new Faults\ShelfResource], []];
});

it('refuses a hook under the name that Filament gives it, where nothing else can be meant', function () {
    $named = new class extends Faults\ShelfResource
    {
        /**
         * @param  array<string, mixed>  $data
         * @return array<string, mixed>
         */
        protected function mutateFormDataBeforeCreate(array $data): array
        {
            return $data;
        }
    };
    $helped = new class extends Faults\ShelfResource
    {
        public function mutateBeforeCreate(array $attributes): array
        {
            return $this->mutateFormDataBeforeCreate($attributes);
        }

        /**
         * @param  array<string, mixed>  $data
         * @return array<string, mixed>
         */
        public function mutateFormDataBeforeCreate(array $data): array
        {
            return $data;
        }

        public function afterTerm(Course $course): void {}

        public function beforeMonday(): string
        {
            return 'Sunday';
        }
    };

    expect(problems(fn (Declarations $declarations) => $declarations->check([$named])))->toBe([$named::class.'::mutateFormDataBeforeCreate() is no hook, so the panel never runs it. Name it mutateBeforeCreate(), or make a helper of yours private.'])
        ->and(problems(fn (Declarations $declarations) => $declarations->check([$helped])))->toBe([])
        ->and(HookNames::advice($helped, Course::class))->toBe([$helped::class.'::afterTerm() reads like a hook and is none, so the panel never runs it. The hooks are afterReorder(), afterCreate(), afterSave(), afterDelete(). One that your own code calls may stay.']);
});

it('asks for a null where a second blank text breaks a unique index', function () {
    $told = fn (Closure $configure): bool => str_contains(implode(problems(fn (Declarations $declarations) => $declarations->checkWithSchema([new Faults\AskedResource($configure)]))), 'TextInput [phone] is unique and may be left blank: add `nullable()`, or a second blank value breaks its unique index.');

    expect($told(fn (TextInput $phone): TextInput => $phone->unique()))->toBeTrue()
        ->and($told(fn (TextInput $phone): TextInput => $phone->unique()->nullable()))->toBeFalse()
        ->and($told(fn (TextInput $phone): TextInput => $phone->unique()->required()))->toBeFalse()
        ->and($told(fn (TextInput $phone): TextInput => $phone->unique()->mutateDehydratedStateUsing(fn (?string $typed): ?string => $typed ?: null)))->toBeFalse()
        ->and($told(fn (TextInput $phone): TextInput => $phone))->toBeFalse();
});

it('takes a column of a list where the text shows its values', function (TextColumn $column, bool $isTaken) {
    expect($column->accepts() === [ValueKind::Json])->toBe($isTaken);
})->with([
    'plain' => fn () => [TextColumn::make((new Columns(Post::class))->settings), false],
    'on lines' => fn () => [TextColumn::make((new Columns(Post::class))->settings)->list(), true],
    'with bullets' => fn () => [TextColumn::make((new Columns(Post::class))->settings)->bulleted(), true],
    'cut' => fn () => [TextColumn::make((new Columns(Post::class))->settings)->limitList(2), true],
]);

it('reports a date format over what holds no moment, and a search of a list', function () {
    $meetups = new /** @extends Halogen\Resource<Meetup> */ class extends Resource
    {
        protected string $model = Meetup::class;

        public function form(Columns $meetup): Form
        {
            return Form::make([]);
        }

        public function table(Columns $meetup): Table
        {
            return Table::make([
                TextColumn::make($meetup->time_zone)->dateTime(),
                TextColumn::make($meetup->opens_at)->time(),
                ColorColumn::make($meetup->color)->searchable(),
                ColorColumn::make($meetup->topics)->searchable(),
            ]);
        }

        public function infolist(Columns $meetup): Infolist
        {
            return Infolist::make([TextEntry::make($meetup->seats)->since()]);
        }
    };
    $members = new /** @extends Halogen\Resource<Member> */ class extends Resource
    {
        protected string $model = Member::class;

        public function form(Columns $member): Form
        {
            return Form::make([]);
        }

        public function table(Columns $member): Table
        {
            return Table::make([
                TextColumn::make($member->joined_at)->dateTime()->timezone('Asia/Tokyo'),
                TextColumn::make($member->born_on)->date()->timezone('Asia/Tokyo'),
            ]);
        }
    };

    expect(array_map(fn (string $problem): string => (string) preg_replace('/^.*::(?=table|infolist)/s', '', $problem), problems(fn (Declarations $declarations) => $declarations->checkWithSchema([$meetups, $members]))))->toBe([
        'infolist(): TextEntry [seats] takes a date, and the column holds a number. Take another column, or cast it in the model.',
        'table(): TextColumn [time_zone] takes a date, and the column holds text. Take another column, or cast it in the model.',
        "table(): ColorColumn [topics] can't be searchable(), since it holds a list, which the search finds no text in.",
        'table(): TextColumn [born_on] shows a date alone, which no time zone shifts: drop `timezone()`.',
    ]);
});

it('reports a relation given for a column, and a column of another model', function () {
    ini_set('zend.exception_ignore_args', '0');
    $relation = new /** @extends Halogen\Resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([TextInput::make($post->author)]); // @phpstan-ignore argument.type
        }

        public function table(Columns $post): Table
        {
            return Table::make([]);
        }
    };
    $other = new /** @extends Halogen\Resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([TextInput::make((new Columns(User::class))->name)]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([]);
        }
    };

    $problems = problems(fn (Declarations $declarations) => $declarations->check([$relation, $other]));

    expect($problems)->toHaveCount(2)
        ->and($problems[0])->toEndWith('::form(): [author] is a relation. TextInput takes a column of the model itself.')
        ->and($problems[1])->toEndWith("TextInput [name] names a column of User, but the resource's model is Post. Take it from the method's argument.");
});

it('names the constructor that takes the column', function (Closure $build, string $reason) {
    ini_set('zend.exception_ignore_args', '0');
    $posts = new /** @extends Halogen\Resource<Post> */ class($build) extends Resource
    {
        protected string $model = Post::class;

        /** @param Closure(Columns<Post>): mixed $build */
        public function __construct(private readonly Closure $build) {}

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            ($this->build)($post);

            return Table::make([]);
        }
    };

    expect(problems(fn (Declarations $declarations) => $declarations->check([$posts]))[0])->toBe($posts::class."::table(): {$reason}");
})->with([
    "a relation's column in make()" => [fn (Columns $post) => TextColumn::make($post->author->name), '[author.name] is a column of a relation. Use TextColumn::relationship($post->author->name).'], // @phpstan-ignore argument.type, property.notFound, property.nonObject
    "a relation's column that no constructor takes" => [fn (Columns $post) => ToggleColumn::make($post->author->name), '[author.name] is a column of a relation. ToggleColumn takes a column of the model itself.'], // @phpstan-ignore argument.type, property.notFound, property.nonObject
    'a relation in make()' => [fn (Columns $post) => TextColumn::make($post->author), '[author] is a relation. Name one of its columns in TextColumn::relationship($post->author->...).'], // @phpstan-ignore argument.type, property.notFound
    "the model's column in relationship()" => [fn (Columns $post) => TextColumn::relationship($post->title), '[title] is a column of the model itself. Use TextColumn::make($post->title).'], // @phpstan-ignore argument.type, property.notFound
    'a string' => [fn () => TextColumn::make('title'), '[title] is a string. Take the column from the argument of the method: TextColumn::make($post->title).'], // @phpstan-ignore argument.type
    'a string of a relation' => [fn () => TextColumn::make('author.name'), '[author.name] is a string. Take the column from the argument of the method: TextColumn::relationship($post->author->name).'], // @phpstan-ignore argument.type
]);

it('names the constructor where PHP leaves the arguments out of its errors', function () {
    ini_set('zend.exception_ignore_args', '1');
    $posts = new /** @extends Halogen\Resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([TextColumn::make($post->author->name)]); // @phpstan-ignore argument.type
        }
    };

    expect(problems(fn (Declarations $declarations) => $declarations->check([$posts]))[0])->toEndWith('::table(): The argument is a column of a relation. Use TextColumn::relationship().');
});

it('names a resource that has no model', function () {
    expect(fn () => (new LedgerResource)->slug())->toThrow(LogicException::class, LedgerResource::class.' names no model, and [App\Models\Ledger] is none. Declare it on the class, as in `protected string $model = Post::class;`.');
});

it('reports a model without a key of one column', function (?array $key) {
    Faults\Seat::$key = $key;

    expect(problems(fn (Declarations $declarations) => $declarations->check([new Faults\SeatResource])))
        ->toBe([Faults\SeatResource::class.': '.Faults\Seat::class.' has no key of one column, by which the panel finds a record. Add a column such as an ID to its table, and name it in $primaryKey.']);
})->with(['none' => [null], 'several' => [['row', 'number']]]);

it('reports a model without a policy, and a policy that leaves out what the pages ask for', function () {
    $comments = new /** @extends Halogen\Resource<Comment> */ class extends Resource
    {
        protected string $model = Comment::class;

        public function form(Columns $comment): Form
        {
            return Form::make([]);
        }

        public function table(Columns $comment): Table
        {
            return Table::make([]);
        }
    };
    $check = fn (): array => problems(fn (Declarations $declarations) => $declarations->check([$comments]));
    expect($check())->toHaveCount(1)->and($check()[0])->toEndWith('Comment has no policy, so the panel lets nobody reach it. Write one with `php artisan make:policy`.');

    // Laravel doesn't ask `before()` for an ability that the policy lacks.
    Gate::policy(Comment::class, (new class
    {
        public function before(User $user): bool
        {
            return true;
        }

        public function viewAny(User $user): bool
        {
            return true;
        }
    })::class);
    expect($check())->toHaveCount(1)->and($check()[0])->toEndWith('lacks create(), update(), delete(). Add the methods.');
});

it('reports a policy that refuses the users of the panel\'s guard', function () {
    config()->set(['auth.providers.users.model' => Keeper::class, 'auth.guards.customers' => ['driver' => 'session', 'provider' => 'customers'], 'auth.providers.customers' => ['driver' => 'eloquent', 'model' => Customer::class]]);
    $comments = new /** @extends Halogen\Resource<Comment> */ class extends Resource
    {
        protected string $model = Comment::class;

        public function form(Columns $comment): Form
        {
            return Form::make([]);
        }

        public function table(Columns $comment): Table
        {
            return Table::make([]);
        }
    };
    $check = fn (object $policy, string $guard): array => problems(function (Declarations $declarations) use ($comments, $policy, $guard): void {
        Gate::policy(Comment::class, $policy::class);
        $declarations->check([$comments], Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->guard($guard)->definition());
    });
    $ofKeepers = new class
    {
        public function viewAny(Keeper $user): bool
        {
            return true;
        }

        public function create(Keeper $user): bool
        {
            return true;
        }

        public function update(Keeper $user): bool
        {
            return true;
        }

        public function delete(Keeper $user): bool
        {
            return true;
        }
    };
    $ofBoth = new class
    {
        public function viewAny(Keeper|Customer $user): bool
        {
            return true;
        }

        public function create(?Customer $user): bool
        {
            return true;
        }

        public function update(Authenticatable $user): bool
        {
            return true;
        }

        /** @param Customer $user */
        public function delete($user): bool
        {
            return true;
        }
    };

    expect($check($ofKeepers, 'customers'))->toHaveCount(1)
        ->and($check($ofKeepers, 'customers')[0])->toEndWith('::viewAny() takes ['.Keeper::class."], and the panel's guard logs in [".Customer::class.'], so the ability answers an error. Type its user as ['.Customer::class.'], or as both if the rest of your application uses the policy too.')
        ->and($check($ofKeepers, 'web'))->toBe([])
        ->and($check($ofBoth, 'customers'))->toBe([]);
});

it('reports what a field asks for that its column cannot give', function () {
    $members = new /** @extends Halogen\Resource<Member> */ class extends Resource
    {
        protected string $model = Member::class;

        public function form(Columns $member): Form
        {
            return Form::make([
                TextInput::make($member->handle)->maxValue(5),
                TextInput::make($member->age)->maxLength(5),
                TextInput::make($member->note)->password()->requiredOn(Operation::Create),
                TextInput::make($member->password)->password(),
                TextInput::make($member->plan)->revealable()->nullable(),
                Toggle::make($member->agreed)->accepted()->declined(),
                DateTimePicker::make($member->joined_at)->timezone('Mars/Olympus'),
                DateTimePicker::make($member->born_on)->timezone('Asia/Tokyo'),
            ]);
        }

        public function table(Columns $member): Table
        {
            return Table::make([]);
        }
    };

    expect(array_map(fn (string $problem): string => substr($problem, (int) strpos($problem, 'form(): ')), problems(fn (Declarations $declarations) => $declarations->checkWithSchema([$members]))))->toBe([
        "form(): TextInput [handle] is text, which `minValue()`, `maxValue()`, `step()` and `multipleOf()` can't bound: use `maxLength()`, or make it `numeric()`.",
        "form(): TextInput [age] is a number, which `minLength()` and `maxLength()` can't bound: use `minValue()` and `maxValue()`.",
        "form(): TextInput [note] would store a password as the user types it: cast it to 'hashed' in the model.",
        'form(): TextInput [password] may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.',
        "form(): TextInput [plan] reveals a password that it doesn't mask: call `password()` too.",
        'form(): TextInput [plan] may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.',
        'form(): Toggle [agreed] asks for both on and off: keep `accepted()` or `declined()`.',
        "form(): DateTimePicker [joined_at] has the time zone [Mars/Olympus], which isn't in the IANA database.",
        'form(): DateTimePicker [born_on] picks a date alone, which no time zone shifts: drop `timezone()`.',
    ]);
});

it('reports options, bounds and standards that a field cannot keep', function () {
    $meetups = new /** @extends Halogen\Resource<Meetup> */ class extends Resource
    {
        protected string $model = Meetup::class;

        public function form(Columns $meetup): Form
        {
            return Form::make([
                Select::make($meetup->format)->options(['online' => 'Online', 'hybrid' => 'Hybrid']),
                Select::make($meetup->time_zone),
                Select::make($meetup->topics)->options(['rust' => 'Rust'])->default('rust', 'go'),
                Select::country($meetup->country)->options(['VN' => 'Vietnam'])->nullable(),
                Select::make($meetup->seats)->options(['many' => 'Many'])->minItems(1),
                CheckboxList::make($meetup->rooms)->options([1 => 'First floor'])->descriptions([2 => 'Upstairs'])->icons([1 => Icon::House])->disabledOptions(3),
                Radio::make($meetup->noise),
                ToggleButtons::make($meetup->languages)->multiple()->options(['en' => 'English'])->hiddenButtonLabels(),
                TagsInput::make($meetup->tags),
                TagsInput::separated($meetup->keywords, ' ')->nullable(),
                TagsInput::separated($meetup->serial, ',')->withoutNewTags(),
                ColorPicker::make($meetup->color)->nullable()->swatches('red'),
                ColorPicker::make($meetup->tint)->nullable(),
                IconPicker::make($meetup->icon)->only(Icon::Mic)->default(Icon::Bell),
                Slider::range($meetup->ages)->nullable()->minValue(10)->maxValue(10),
                OneTimeCodeInput::make($meetup->door_code)->nullable()->length(0),
                PhoneInput::make($meetup->phone)->nullable()->only('VN', 'XX')->defaultCountry('SG'),
                TimePicker::make($meetup->opens_at)->minTime('7:00')->minutesStep(60),
                DateTimePicker::make($meetup->party_at)->withoutTimezone()->timezone('Asia/Tokyo'),
                TextInput::make($meetup->id)->mergeTags(['first_name' => 'First name'])->mask('99')->money('XXX'),
            ]);
        }

        public function table(Columns $meetup): Table
        {
            return Table::make([]);
        }
    };

    expect(array_map(fn (string $problem): string => substr($problem, (int) strpos($problem, 'form(): ') + 8), problems(fn (Declarations $declarations) => $declarations->checkWithSchema([$meetups]))))->toBe([
        "Select [format] offers [hybrid], which the model's cast can't hold.",
        'Select [time_zone] offers nothing: call `options()`.',
        'Select [topics] takes text or a number, and the column holds JSON. Take another column, or cast it in the model.',
        'Select [country] offers the codes of a standard: name those that it offers with `only()`, and drop `options()`, `optionGroups()` and what disables one or finds others.',
        'Select [seats] counts or moves the values that it chooses, and it chooses one: call `multiple()`.',
        "Select [seats] offers [many], which the model's cast can't hold.",
        "CheckboxList [rooms] disables [3], which it doesn't offer.",
        "CheckboxList [rooms] has `descriptions()` for [2], which it doesn't offer.",
        'Radio [noise] offers nothing: call `options()`.',
        'ToggleButtons [languages] hides the labels of its buttons, which then need `icons()` and `tooltips()` for every option.',
        'TagsInput [keywords] separates its tags with nothing but space, which a tag may hold.',
        'TagsInput [serial] takes only the tags that it suggests, and suggests none: add `suggestions()`, or keep the tags in a related value that finds options.',
        "ColorPicker [color] offers [red], which isn't a color in hex.",
        'ColorPicker [tint] may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.',
        "IconPicker [icon] starts with [bell], which it doesn't offer.",
        'Slider [ages] slides from 10 to 10, which leaves it no room.',
        'OneTimeCodeInput [door_code] has 0 digits: take from 1 to 255.',
        "PhoneInput [phone] names [XX], which isn't the ISO 3166-1 code of a country with phone numbers.",
        'PhoneInput [phone] defaults to [SG], which `only()` leaves out.',
        "TimePicker [opens_at] has the time [7:00], which isn't one of day, such as `07:00`.",
        'TimePicker [opens_at] steps by 60 minutes: take from 1 to 59.',
        'DateTimePicker [party_at] picks a time that no time zone shifts: drop `timezone()` or `withoutTimezone()`.',
        "TextInput [id] is a number, which `mergeTags()` can't fill: use a text column.",
        "TextInput [id] is a number, which `mask()` can't shape: use `moneyMask()`.",
        "TextInput [id] has the currency [XXX], which isn't an ISO 4217 code. Use its three letters, such as EUR.",
        'TextInput [id] may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.',
    ]);
});

it('reports what a field that chooses records cannot offer', function () {
    $series = new /** @extends Halogen\Resource<Series> */ class extends Resource
    {
        protected string $model = Series::class;

        public function recordTitle(Columns $series): Column
        {
            return $series->title;
        }

        public function form(Columns $series): Form
        {
            /** @var RelatedColumn<BelongsToMany<Issue, Series>, string> $issue */
            $issue = $series->issue->title;
            /** @var RelatedColumn<BelongsTo<Tag, Series>, string> $tag */
            $tag = $series->tags->name;

            return Form::make([
                Select::belongsToMany($issue)->label('Issues'),
                CheckboxList::belongsToMany($series->publication->name), // @phpstan-ignore argument.type
                Select::relationship($tag)->label('Tag'),
                Select::belongsToMany($series->editors->password)->searchableColumns($series->parent->title),
                Select::relationship($series->issue->title)->ignoreRecord()->searchable()
                    ->createOptionFormUsing(fn ($issue) => Form::make([TextInput::make($issue->note)->nullable(), TextInput::make($issue->id)])),
                TreeSelect::relationship($series->parent->title, $series->issue->title), // @phpstan-ignore argument.type, argument.type
                MorphToSelect::make($series->lead, [
                    MorphType::make(Article::class, fn ($article) => $article->title),
                    MorphType::make(Venue::class, fn ($venue) => $venue->name),
                ])->nullable(),
                Select::make($series->beat)->nullable()->optionsUsing(fn (string $desk): array => [], $series->desk)->icons(['books' => Icon::Book]),
                Select::make($series->city)->nullable()->searchResultsUsing(fn (string $search): array => []),
                Radio::make($series->title)->options(['film' => 'Film'])->optionsUsing(fn (string $city): array => [], $series->city)->descriptions(['film' => 'On screen']),
                ToggleButtons::make($series->position)->optionsUsing(fn (string $desk): array => [], $series->desk)->hiddenButtonLabels(),
            ]);
        }

        public function tenantOwnershipRelationship(Columns $series): Relation
        {
            return $series->publication;
        }

        public function table(Columns $series): Table
        {
            return Table::make([]);
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->check([$series, new IssueResource, new TagResource, new StaffResource, new ArticleResource], Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->databaseNotifications()->tenant(Publication::class)->definition()));

    expect(array_map(fn (string $problem): string => str_replace('Halogen\Tests\Fixtures\Newsroom\\', '', substr($problem, (int) strpos($problem, '(): ') + 4)), $problems))->toBe([
        'Select [issue.title] needs a BelongsToMany relation, and issue() is a BelongsTo.',
        'CheckboxList [publication.name] needs a BelongsToMany relation, and publication() is a BelongsTo.',
        'Select [tags.name] needs a BelongsTo relation, and tags() is a BelongsToMany.',
        'Select [editors.password] searches [title] of Series, and it offers records of Editor.',
        'Select [editors.password] would tell what Editor hides, its [password].',
        "Select [issue.title] offers records of Issue, which the form doesn't edit: drop `ignoreRecord()`.",
        "Select [issue.title]: createOptionFormUsing() has [id], which IssueResource's own form lacks.",
        'Select [issue.title]: createOptionFormUsing() leaves out [title], which IssueResource requires.',
        'TreeSelect [parent.title] nests its records by a column of issue: name one of parent.',
        'MorphToSelect [lead_id]: the panel has no resource of Venue, whose query and policy say which records it offers. Create one with `php artisan make:halogen-resource Halogen/Tests/Fixtures/Newsroom/Venue --panel=desk`.',
        'Select [beat] finds its options on each request, and `icons()` draws those of fixed ones: drop it.',
        'Select [beat] finds its options from [desk], which the form has no field of.',
        'Select [city] finds its options as the user types and labels none of them: add `optionLabelsUsing()`, which names the values that it holds and checks those of a write.',
        'Radio [title] finds its options on each request: drop the setters that fix or disable one.',
        'Radio [title] finds its options on each request, and `descriptions()` names fixed ones: drop it.',
        'ToggleButtons [position] hides the labels of its buttons, and `optionsUsing()` gives no icon to show instead: drop `hiddenButtonLabels()`.',
        'ToggleButtons [position] finds its options from [desk], which the form has no field of.',
    ]);
});

it('checks the fields that layouts hold, and the layouts', function () {
    $posts = new /** @extends resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([
                Tabs::make([
                    Tab::make('Text')->visibleFor('proofread')->schema([
                        Section::make('Titles')->visibleFor('proofread')->schema([TextInput::make($post->title), DateTimePicker::make($post->created_at)->timezone('Mars/Olympus')]),
                    ]),
                    Tab::make('Text'),
                    Tab::make('…'),
                ])->activeTab(4),
                Wizard::make([])->startOnStep(2),
                Section::make('Status')->visibleWhen(field($post->status)->eq('live'))->schema([Select::enum($post->status)]),
                Section::make('Fee')->hiddenWhen(field($post->featured)->isTrue())->schema([TextInput::make($post->fee)->nullable()]),
                Toggle::make($post->featured)->disabledWhen(field($post->fee)->filled()),
                Group::make()->hiddenOn(Operation::Edit)->schema([DateTimePicker::make($post->published_at)]),
                Group::make()->hiddenOn(Operation::Create)->schema([DateTimePicker::make($post->published_at)]),
                TextInput::make($post->title)->hiddenOn(Operation::Create),
                Image::decorative('/rule.png')->width(-1),
            ]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([]);
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->check([$posts]));

    expect(array_map(fn (string $problem): string => substr($problem, (int) strpos($problem, '(): ') + 4), $problems))->toBe([
        "DateTimePicker [created_at] has the time zone [Mars/Olympus], which isn't in the IANA database.",
        'two fields write [title] on one page. Keep one, or hide one there.',
        'Tabs has a tab without a letter or a digit in its label: give it a `key()`.',
        'Tabs has two tabs with the key [text]: give one a `key()`.',
        'Tabs opens at the tab 4, and has 3: give `activeTab()` a position from 1.',
        'Tab asks for the ability [proofread], which PostPolicy lacks. Add the method.',
        'Wizard has no step.',
        'The image [/rule.png] has a width below 0.',
        'the conditions that hide or disable [status] and [fee] and [featured] read these fields themselves, so the form never settles which of them it submits. Remove one of the conditions.',
    ]);
});

it('checks the buttons that save a form', function () {
    $posts = new /** @extends resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([
                Select::enum($post->status),
                TextInput::make($post->title)->disabled(),
                FileUpload::make($post->settings)->disk('local'),
            ])->saveButtons([
                SaveButton::make('publish')->set($post->status, Status::Published)->visibleFor('proofread'),
                SaveButton::make('publish')->set($post->status, Status::Draft),
                SaveButton::make('save'),
                SaveButton::make('rename')->set($post->title, 'Untitled')->set($post->fee, '10.00')->set($post->settings, ['a.png']),
            ]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([]);
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->check([$posts]));

    expect(array_map(fn (string $problem): string => substr($problem, (int) strpos($problem, '(): ') + 4), $problems))->toBe([
        'two save buttons are [publish]. Give each a name of its own.',
        'the save button [publish] asks for the ability [proofread], which PostPolicy lacks. Add the method.',
        'the save button [save] sets nothing, as the form\'s own save does. Give it a field with set().',
        'the save button [rename] sets [title], which no page of the form writes.',
        'the save button [rename] sets [fee], which the form has no field for. Add one: Hidden::make() shows nothing.',
        'the save button [rename] sets [settings]. It sets no password, file, list of items or translatable field.',
    ]);
});

it('refuses a template whose fields and braces do not match', function (string $template, string $message) {
    $member = new Columns(Member::class);

    expect(fn () => TextInput::make($member->note)->deriveFromTemplate($template, $member->handle))->toThrow(InvalidArgumentException::class, $message);
})->with([
    ['{} {}', 'more `{}` than fields'],
    ['none', 'a `{}` for each'],
    ['{handle}', 'a lone `{`'],
]);

it('lists what keeps an action from its place or from a run', function () {
    $resource = new class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([])->recordActions([
                Desk\Publish::class,
                Desk\Publish::using(fn (Definition $action): Definition => $action->label('Again')),
                Desk\Retitle::using(fn (Definition $action): Definition => $action->keyBindings(KeyBinding::make(Key::K)->primary(), KeyBinding::make(Key::P)->primary()->shift(), KeyBinding::make(Key::Enter))),
                Desk\Assign::using(fn (Definition $action): Definition => $action->schema(Desk\AssignInput::class, fn (Columns $input): array => [
                    TextInput::make($input->token)->unique()->confirmed(),
                    TextInput::make($input->fee)->visibleFor('viewFee'),
                ])->accessSelectedRecords(Desk\AssignInput::class, fn (Columns $input): Column => $input->token)),
                Desk\Export::using(fn (Definition $action): Definition => $action->atomic()->queued()->withoutDatabaseTransactions()),
                Desk\Publish::using(fn (Definition $action): Definition => $action->name('recall')->undoable()->queued()),
                Faults\Publish::using(fn (Definition $action): Definition => $action->name('wrong')),
                Desk\Publish::using(fn (Definition $action): Definition => $action->name('Publish now')),
                UrlAction::make('Read'),
                DeleteBulkAction::make(),
            ])->toolbarActions([
                Desk\PublishSelected::using(fn (Definition $action): Definition => $action->downloads()->modalHeadingUsing(fn (): string => 'Publish')->optimisticUsing(fn (): RowPatch => RowPatch::make())),
                UrlAction::make('Guide')->url('/guide'),
            ]);
        }

        public function indexHeaderActions(): array
        {
            return [
                Desk\SyncFeed::using(fn (Definition $action): Definition => $action->visibleUsing(fn (Post $post): bool => true)->requiresVersion()->withoutOverlapping()->withoutDatabaseTransactions()->rateLimitedNotificationUsing(fn (): Notification => Notification::make('Wait'))),
                UrlAction::make('Mine')->url('/mine')->visibleFor('update'),
                UrlAction::make('Theirs')->url('/theirs')->visibleFor('nope'),
            ];
        }
    };
    $found = array_map(
        fn (string $problem): string => (string) preg_replace('/^.*?(?:::|: )/', '', str_replace(['Halogen\Tests\Fixtures\Desk\\', $resource::class], ['', 'It'], $problem)),
        problems(fn (Declarations $declarations) => $declarations->check([$resource, new Admin\UserResource])),
    );

    expect($found)->toBe([
        'table() recordActions: two actions are [publish]. Give one a name() of its own.',
        'table() recordActions: [assign] AssignInput takes the ticked rows as $token, which needs to be an array.',
        'table() recordActions: [assign] [token] takes the ticked rows: remove its field from the modal.',
        'table() recordActions: [assign] AssignInput takes a $author_id, and the form has no field of it. Let it be null, or give it a default.',
        'table() recordActions: [assign]: TextInput [token] has a rule that reads [token_confirmation], and the form has no field of it. Add the field.',
        'table() recordActions: [assign]: TextInput [token] is a value that no record holds, so no other can have it: name a column with `uniqueIn()`.',
        'table() recordActions: [assign]: TextInput [fee] runs on no record, and PostPolicy::viewFee() takes one. Drop its record, or ask for another ability.',
        "table() recordActions: [export] can't be atomic(), which writes every record of a bulk action or none, and this runs once: remove it.",
        'table() recordActions: [export] is atomic(), so it runs in a transaction: remove its withoutDatabaseTransactions().',
        "table() recordActions: [recall] runs on the queue, after the request: it can't take an upload, change its row at once or be undoable().",
        'table() recordActions: [wrong] has the footer action [assign], which needs to implement FooterAction.',
        'table() recordActions: [wrong] [titel] has no parameter of the constructor of PublishInput.',
        'table() recordActions: [wrong]: Toggle [title] takes a boolean, and the input holds text.',
        'table() recordActions: [Publish now] is no ID for an address: name() it with lowercase letters, digits and hyphens.',
        'table() recordActions: [read] has no URL: name it with url() or urlUsing().',
        "table() recordActions: [delete] can't run there: it runs on the selected records, so place it in the toolbar.",
        "table() toolbarActions: [publish-selected] can't download a file: it runs on each record by itself. Extend BulkCollectionAction, which makes one file of the selection.",
        'table() toolbarActions: [publish-selected] reads its modal from one record, and runs on none, or on many.',
        "table() toolbarActions: [publish-selected] patches each row by its record with optimisticUsing(), which a bulk action can't: call optimistic().",
        "table() toolbarActions: [guide] can't run there: it runs on no selection, so place it on the rows or in a page's header.",
        'indexHeaderActions(): [sync-feed] runs on no record, and the closure of its visibleUsing(), disabledUsing(), badge or URL takes one. Drop the parameter.',
        'indexHeaderActions(): [sync-feed] has a timeout() or withoutOverlapping(), which a run on the queue alone has: call queued().',
        'indexHeaderActions(): [sync-feed] has rateLimitedNotificationUsing() and no limit to go over: call rateLimit().',
        'indexHeaderActions(): [sync-feed] runs in no transaction already: remove its withoutDatabaseTransactions().',
        'indexHeaderActions(): [sync-feed] has requiresVersion(), and runs on no record: remove it.',
        'indexHeaderActions(): [mine] runs on no record, and PostPolicy::update() takes one. Drop its record, or ask for another ability.',
        'indexHeaderActions(): [theirs] asks for the ability [nope], which PostPolicy lacks. Add the method.',
        "the list's [retitle] binds mod+k, which opens the command palette. Give it another key.",
        "the list's [retitle] binds mod+shift+p, which runs [publish]. Give it another key.",
        "the list's [retitle] binds enter, which presses the focused button. Give it another key.",
        "the list's [recall] binds mod+shift+p, which runs [retitle]. Give it another key.",
        "the list's [Publish now] binds mod+shift+p, which runs [recall]. Give it another key.",
    ]);
});

it('refuses values to reveal where no page answers with them', function () {
    $resource = new /** @extends resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([])
                ->recordActions([
                    Desk\Publish::using(fn (Definition $action): Definition => $action->reveals()->queued()),
                    Desk\Export::using(fn (Definition $action): Definition => $action->reveals()),
                    Desk\Retitle::using(fn (Definition $action): Definition => $action->reveals()),
                ])
                ->toolbarActions([Desk\PublishSelected::using(fn (Definition $action): Definition => $action->reveals())]);
        }
    };

    $problems = implode("\n", problems(fn (Declarations $declarations) => $declarations->check([$resource, new Admin\UserResource])));
    expect($problems)
        ->toContain('[publish] reveals() values, which only the page that ran it shows: drop that, or its queued(), downloads() and openable().')
        ->toContain('[export] reveals() values, which only the page that ran it shows')
        ->toContain("[publish-selected] can't reveal values: it runs on each record by itself.");
    expect($problems)->not->toContain('[retitle] reveals()');
});

it('dumps no revealed value', function () {
    $dump = print_r(ActionResult::reveal(RevealedValues::make('API key rotated')->value('API key', 'key_live_1')), true);
    expect($dump)->toContain('API key rotated');
    expect($dump)->not->toContain('key_live_1');
});

it('lists what keeps an action from a form, and a form from a modal', function () {
    $talks = new /** @extends resource<Talk> */ class extends Resource
    {
        protected string $model = Talk::class;

        public function form(Columns $talk): Form
        {
            return Form::make([
                Section::make('Review')->headerActions([
                    Agenda\Praise::using(fn (Definition $action): Definition => $action->label('Praise it')->visibleUsing(fn (Talk $talk): bool => true)),
                    Agenda\Praise::class,
                    SaveSectionAction::make(),
                    DeleteAction::make(),
                ])->footerActions([SaveSectionAction::make()]),
                Callout::make('Fees')->footerActions([SaveSectionAction::make()]),
            ]);
        }

        public function table(Columns $talk): Table
        {
            return Table::make([])->recordActions([
                Agenda\Plan::using(fn (Definition $action): Definition => $action->schema(Agenda\PlanInput::class, fn (Columns $input): array => [
                    TextInput::make($input->title)->required()->disabledWhen(field($input->link)->filled()),
                    Toggle::make($input->is_remote),
                    Section::make('Stream')->visibleWhen(field($input->title)->filled())->visibleFor('pay')->schema([TextInput::make($input->link), TextInput::make($input->link)])->headerActions([Agenda\Praise::class]),
                    Tabs::make([]),
                ])),
            ]);
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->check([$talks]));

    expect(array_map(fn (string $problem): string => (string) preg_replace('/^.*?::/', '', $problem), $problems))->toBe([
        'form(): the section [Review] saves itself from its header: move SaveSectionAction to its footer.',
        'form(): the callout [Fees] has no fields to save: remove SaveSectionAction.',
        "form(): [praise] runs on the form as the user fills it in: keep slideOver(), its modal's closures, its version, download, revealed values, undo, footer, key bindings, count and row patch out of its definition.",
        "form(): [delete] can't run there: it runs on one record, so place it on the rows, or in the header of a record's page.",
        'form(): two actions are [praise]. Give one a name() of its own.',
        'table() recordActions: [plan]: two fields write [link] on one page. Keep one, or hide one there.',
        'table() recordActions: [plan]: Section runs on no record, and Halogen\Tests\Fixtures\Agenda\TalkPolicy::pay() takes one. Drop its record, or ask for another ability.',
        'table() recordActions: [plan]: Tabs has no tab.',
        "table() recordActions: [plan]: only the form of a resource's create and edit pages, and that of a FormPage, runs actions on what it holds. Remove them.",
        'table() recordActions: [plan]: the conditions that hide or disable [title] and [link] read these fields themselves, so the form never settles which of them it submits. Remove one of the conditions.',
    ]);
});

it("lists what keeps the modal of a form's action from working in the browser alone", function () {
    $talks = new /** @extends resource<Talk> */ class extends Resource
    {
        protected string $model = Talk::class;

        public function form(Columns $talk): Form
        {
            return Form::make([
                Section::make('Review')->headerActions([
                    Desk\QuoteFee::using(fn (Definition $action): Definition => $action->slideOver()->schema(Desk\QuoteFeeInput::class, fn (Columns $input): array => [
                        TextInput::make($input->hours)->integer()->required()->afterStateUpdated(fn (): null => null),
                    ])),
                    Agenda\InviteSpeakers::class,
                ]),
            ]);
        }

        public function table(Columns $talk): Table
        {
            return Table::make([]);
        }
    };
    $problems = array_map(fn (string $problem): string => (string) preg_replace('/^.*?::/', '', $problem), problems(fn (Declarations $declarations) => $declarations->check([$talks])));

    $browserAlone = 'runs on the form, and its modal works in the browser alone: none of its fields searches its options, uploads files, as an editor with attachments does, has an afterStateUpdated() or asks a policy, and none of its steps has an afterValidation(). Ask for such a value on the form itself.';

    expect($problems)
        ->toContain('form(): [quote-fee] runs on the form as the user fills it in: keep slideOver(), its modal\'s closures, its version, download, revealed values, undo, footer, key bindings, count and row patch out of its definition.')
        ->toContain("form(): [quote-fee] {$browserAlone}", "form(): [invite-speakers] {$browserAlone}");
});

it('refuses an action of a page that a simple resource lacks', function () {
    $resource = new class extends Resource
    {
        protected string $model = Post::class;

        public function isSimple(): bool
        {
            return true;
        }

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([])->recordActions([ViewAction::make()]);
        }

        public function editHeaderActions(Columns $post): array
        {
            return [];
        }

        public function recordSubNavigation(): array
        {
            return [SubNavigationPage::view(), SubNavigationPage::edit()];
        }
    };

    expect(array_map(fn (string $problem): string => str_replace($resource::class, 'It', $problem), problems(fn (Declarations $declarations) => $declarations->check([$resource]))))->toBe([
        'It::recordSubNavigation(): a simple resource has no edit page.',
        'It::editHeaderActions(): a simple resource has no such page. Place its actions on the table or in indexHeaderActions().',
    ]);
});

it('refuses a tab listed twice', function () {
    $resource = new class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([]);
        }

        public function recordSubNavigation(): array
        {
            return [SubNavigationPage::view(), SubNavigationPage::edit(), SubNavigationPage::view()];
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->check([$resource]));

    expect($problems)->toHaveCount(1)
        ->and($problems[0])->toEndWith('recordSubNavigation() lists the page [View] twice.');
});

it('passes the lists and the editors whose items the models and the tables hold', function () {
    expect(problems(fn (Declarations $declarations) => $declarations->checkWithSchema([new Festival\FestivalResource, new Festival\SlotResource, new Festival\CueResource, new Festival\BandResource], Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->databaseNotifications()->filesDisk('local')->definition())))->toBe([]);
});

it('reports what the items of a list cannot hold', function () {
    $festivals = new /** @extends Halogen\Resource<Festival\Festival> */ class extends Resource
    {
        protected string $model = Festival\Festival::class;

        public function form(Columns $festival): Form
        {
            return Form::make([
                TextInput::make($festival->title)->required()->distinct(),
                Repeater::make($festival->speakers, Festival\Speaker::class, fn (Columns $speaker): array => [
                    TextInput::make($festival->title),
                    TextInput::make($speaker->topic)->unique(),
                    TextInput::make($speaker->email)->password(),
                    TextInput::make($speaker->name)->visibleFor('sing'),
                    TextInput::make($speaker->name),
                ])->maxItems(600),
                BlockBuilder::make($festival->sections)->blocks([
                    BuilderBlock::make('story', Festival\Story::class, fn (Columns $story): array => [
                        Select::records($story->band_id, Post::class, fn (Columns $post) => $post->title),
                        Repeater::hasMany($festival->slots, fn (Columns $slot): array => [TextInput::make($slot->title)]),
                    ]),
                ]),
                Repeater::hasMany($festival->slots, fn (Columns $slot): array => [
                    TextInput::make($slot->festival_id)->integer(),
                    Repeater::hasMany($slot->cues, fn (Columns $cue): array => [TextInput::make($cue->name)]),
                ])->orderColumn(fn (Columns $slot) => $slot->title), // @phpstan-ignore argument.type
                Repeater::belongsToMany($festival->bands->name, Pivot::class, fn (Columns $pivot): array => []),
                RichEditor::make($festival->programme)->customBlocks(Festival\FaultyBlock::class),
            ]);
        }

        public function table(Columns $festival): Table
        {
            return Table::make([]);
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->checkWithSchema([$festivals, new Festival\SlotResource, new Festival\BandResource]));

    expect(array_map(fn (string $problem): string => str_replace(['Halogen\Tests\Fixtures\Festival\\', 'Illuminate\Database\Eloquent\Relations\\'], '', substr($problem, (int) strpos($problem, '(): ') + 4)), $problems))->toBe([
        'Repeater [speakers] takes more items than its maxItemsForProcessing() reads.',
        'Repeater [speakers]: two fields write [name] on one page. Keep one, or hide one there.',
        "Repeater [speakers]: TextInput [title] names a column of Festival, and the item is of Speaker: take it from the closure's argument.",
        'Repeater [speakers]: TextInput [topic] is a value that no record holds, so no other can have it: name a column with `uniqueIn()`.',
        'Repeater [speakers]: TextInput [email] is never shown again, so the next save would lose it: keep it on the record.',
        'Repeater [speakers]: TextInput [name] asks for the ability [sing], which FestivalPolicy lacks. Add the method.',
        'Repeater [speakers]: [title] has no parameter of the constructor of Speaker.',
        'Builder [sections] [story]: Select [band_id]: the panel has no resource of Post, whose query and policy say which records it offers. Create one with `php artisan make:halogen-resource Halogen/Tests/Fixtures/Models/Post`.',
        'Builder [sections] [story]: Repeater [slots] writes related records, and an item in a column has none.',
        'Builder [sections] [story]: [slots] has no parameter of the constructor of Story.',
        'Repeater [slots]: TextInput [festival_id] may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.',
        'Repeater [slots]: Repeater [cues]: the panel has no resource of Cue, whose query and policy say which records it offers. Create one with `php artisan make:halogen-resource Halogen/Tests/Fixtures/Festival/Cue`.',
        'Repeater [slots]: an item writes [festival_id], which the relation sets. Remove the field.',
        'Repeater [slots]: orderColumn() [title] takes a number, and the column holds text. Take another column, or cast it in the model.',
        "Repeater [bands.name]: the rows of bands() are of Appearance, and the repeater reads Pivot. Name it with the relation's `using()`.",
        'RichEditor [programme] [faulty]: FaultyBlock takes a $size, and the form has no field of it. Let it be null, or give it a default.',
        'RichEditor [programme] [faulty]: FileUpload [photo] asks the server as the user fills it in, and the form of a block has only its own values. Remove it.',
        "[title] is `distinct()` among the items of a list, and it's in none.",
    ]);
});

it('reports what a layout over one related record cannot hold', function () {
    $gigs = new /** @extends Halogen\Resource<Festival\Gig> */ class extends Resource
    {
        protected string $model = Festival\Gig::class;

        public function form(Columns $gig): Form
        {
            return Form::make([
                TextInput::make($gig->title)->required(),
                TextInput::make($gig->promoter_id)->integer()->nullable(),
                Group::belongsTo($gig->hall, fn (Columns $hall): array => [
                    TextInput::make($hall->name)->required()->distinct()->suffixAction(ShortenTitle::class),
                    Select::records($hall->band_id, Festival\Band::class, fn (Columns $band) => $band->name)->ignoreRecord()->tableSelect(),
                    TextInput::make($hall->email)->currentPassword(),
                    TextInput::make($hall->plan)->visibleFor('sing'),
                    Group::belongsTo($hall->band, fn (Columns $band): array => [TextInput::make($band->name)->required()]),
                ])->hiddenOn(Operation::Create),
                Fieldset::belongsTo($gig->promoter, fn (Columns $promoter): array => [
                    Wizard::make([Step::make('Name')->schema([TextInput::make($promoter->name)->required()])->afterValidation(fn (FormState $state): FormState => $state)]),
                ]),
                Fieldset::hasOne($gig->rider, fn (Columns $rider): array => [TextInput::make($rider->gig_id)->integer()->required(), TextInput::make($rider->contact)]),
                Fieldset::hasOne($gig->latestRider, fn (Columns $rider): array => [TextInput::make($rider->contact)->required()]),
            ]);
        }

        public function table(Columns $gig): Table
        {
            return Table::make([]);
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->checkWithSchema([$gigs, new Festival\HallResource, new Festival\RiderResource, new Festival\BandResource, new Festival\FestivalResource, new Festival\SlotResource, new Festival\CueResource], Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->databaseNotifications()->filesDisk('local')->definition()));

    expect(array_map(fn (string $problem): string => str_replace('Halogen\Tests\Fixtures\Festival\\', '', substr($problem, (int) strpos($problem, '(): ') + 4)), $problems))->toBe([
        "Related record [hall]: a layout edits the related record of [band], which only the form of a resource's own create and edit pages can. Edit it there, or in its own resource.",
        "Related record [hall]: only the form of a resource's create and edit pages, and that of a FormPage, runs actions on what it holds. Remove them.",
        'Related record [hall]: [band_id] opens a table of its options, which only a field of the form itself does. Drop tableSelect().',
        "Related record [hall]: Select [band_id] offers records of Band, which the form doesn't edit: drop `ignoreRecord()`.",
        'Related record [hall]: TextInput [email] takes the current password without masking it: call `password()` too.',
        'Related record [hall]: TextInput [email] asks for the current password, which only the form itself does.',
        'Related record [hall]: TextInput [plan] asks for the ability [sing], which HallPolicy lacks. Add the method.',
        'Related record [hall]: Related record [band] edits the related record, and a field writes [band_id], which relates another. Keep one of the two.',
        'Related record [hall]: [name] is `distinct()` among the items of a list, and one record is none.',
        'Related record [hall] may be hidden or locked on the create page, and [hall_id] takes no null.',
        "Related record [promoter]: a step runs afterValidation(), which only the form's own wizard does.",
        'Related record [promoter] edits the related record, and a field writes [promoter_id], which relates another. Keep one of the two.',
        'Related record [rider]: [gig_id] is the key that the relation sets. Remove the field.',
        'Related record [latestRider] picks its record among several: edit it in its own resource, or through a HasOne without ofMany().',
    ]);
});

it('reports what an infolist shows and cannot, on a page, in a modal and in a form', function () {
    $resource = new /** @extends resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([
                TextEntry::relationship($post->author->name),
                TextEntry::make($post->title)->suffixAction(Desk\Publish::class),
                TextEntry::make($post->status)->iconUsing(fn (Post $post): Icon => Icon::Pin),
                Section::make('Later')->lazy()->schema([TextEntry::make($post->status)->visibleUsing(fn (Post $post): bool => true)]),
            ]);
        }

        public function infolist(Columns $post): Infolist
        {
            return Infolist::make([
                Section::make('Title')->schema([TextInput::make($post->title)]),
                TextEntry::make($post->title)->openUrlInNewTab()->visibleFor('proofread'),
                TextEntry::computed('title', fn (Post $post): string => $post->title),
                KeyValueEntry::make(new Column(Post::class, 'status')),
                TextEntry::make($post->fee)->suffixAction(Desk\Retitle::class),
                TextEntry::relationship($post->author->name)->html()->fileAttachmentsDisk('local'),
                TextEntry::make(new Column(Post::class, 'body'))->markdown()->customBlocks(Festival\BandCard::class),
                Section::make('Comments')->headerActions([Desk\Publish::class, UrlAction::make('Read')])->footerActions([Agenda\Praise::class])->schema([
                    RepeatableEntry::relationship($post->comments)->schema(Post::class, fn (Columns $item): array => [TextEntry::count($item->comments)])->table([]),
                    RepeatableEntry::make($post->settings)->schema(Comment::class, fn (Columns $item): array => [TextEntry::make($item->body), TextEntry::make($item->id)])->table([TableColumn::make('Text')]),
                ]),
            ]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([])->recordActions([
                Desk\Publish::class,
                Desk\Settle::using(fn (Definition $action): Definition => $action->content(fn (Columns $post): Infolist => Infolist::make([
                    TextEntry::make($post->fee)->visibleFor('viewFee'),
                    TextEntry::count($post->comments),
                ]))),
            ])->toolbarActions([]);
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->check([$resource]));

    expect(array_map(fn (string $problem): string => (string) preg_replace('/^.*?::/s', '', $problem), $problems))->toBe([
        'form() has visibleUsing() or lazy(), which read the record of an infolist. A form takes visibleWhen().',
        "form(): TextEntry [author__name] shows a relation, an aggregate or an action, which an infolist's entry alone does.",
        "form(): TextEntry [title] shows a relation, an aggregate or an action, which an infolist's entry alone does.",
        "form(): TextEntry [status] has iconUsing(), which an infolist's entry alone takes. Name each value's icon with icons().",
        'infolist() holds a field, which only a form fills in. Show the value with an entry.',
        "infolist(): Section has actions that an infolist shows nowhere. A section's headerActions() alone show there.",
        'infolist(): TextEntry [title] has openUrlInNewTab() without a URL: call urlUsing().',
        'infolist(): TextEntry [title] asks for the ability [proofread], which PostPolicy lacks. Add the method.',
        'infolist(): KeyValueEntry [status] takes JSON, and the column holds text. Take another column, or cast it in the model.',
        'infolist(): TextEntry [author__name] shows images of a private disk, whose links go to those who may view the record that holds them: show a column of the record itself.',
        'infolist(): TextEntry [body] has customBlocks(), or a disk of attached images, without html(), which shows them.',
        'infolist(): RepeatableEntry [comments] shows the columns of its items alone: take the relations and the repeated entries out of its schema().',
        'infolist(): RepeatableEntry [comments] repeats the records of comments(), and its schema() shows Post.',
        "infolist(): RepeatableEntry [settings] has a table() whose columns don't match its schema(), one for each component.",
        "infolist(): RepeatableEntry [settings] repeats the items of a list, and its schema() shows Comment, which isn't an Input.",
        'infolist(): two entries give [title] values of their own. Name one of them otherwise.',
        "infolist(): the fee entry shows Halogen\\Tests\\Fixtures\\Desk\\Retitle, which runs only where the table's recordActions() or viewHeaderActions() place it: add it to one of them.",
        'infolist(): Section: [read] has no URL: name it with url() or urlUsing().',
        'table() recordActions: [settle]: content(): TextEntry [fee] runs on no record, and PostPolicy::viewFee() takes one. Drop its record, or ask for another ability.',
        "table() recordActions: [settle]: content(): TextEntry [comments_count] shows in a modal, which reads the record's own columns at once: leave out relations, aggregates, actions and lazy() sections.",
    ]);
});

it('names what a relation manager can\'t relate, show or run', function () {
    $resource = new class extends IssueResource
    {
        public function relationManagers(): array
        {
            return [Faults\Relates::class, Faults\Relates::class, Faults\RelatesOne::class];
        }

        public function recordSubNavigation(): array
        {
            return [];
        }

        public function table(Columns $issue): Table
        {
            return Table::make([TextColumn::make($issue->title)])->recordActions([DetachAction::make()]);
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->checkWithSchema([$resource, new ArticleResource, new StaffResource], Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->databaseNotifications()->tenant(Publication::class)->definition()));

    expect(array_map(fn (string $problem): string => str_replace([$resource::class, 'Halogen\Tests\Fixtures\Faults\\', 'Halogen\Tests\Fixtures\Newsroom\\'], ['It', '', ''], $problem), $problems))->toBe([
        'It::table() recordActions: [detach] works on the records of a relation: place it in a relation manager.',
        'It: two relation managers are of [articles]. Keep one.',
        'Relates::form(): Select [author.name] may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.',
        'Relates::form(): TextInput [titel]: the table [articles] has no column [titel]. Did you mean [title]?',
        'Relates::table(): TextColumn [source] names a column of a join row that articles() isn\'t using().',
        'Relates::table() recordActions: [detach] needs a join table, and articles() is a HasMany.',
        'Relates::table() recordActions: [dissociate] empties [issue_id], which holds no null.',
        'Relates::table() recordActions: [replicate] copies a record through its resource\'s create. Place it on the related resource\'s own pages.',
        'Relates::headerActions(): [attach] needs a join table, and articles() is a HasMany.',
        'Relates::joinRowForm(): articles() has no join table.',
        'RelatesOne needs a HasMany, MorphMany, BelongsToMany, MorphToMany or HasManyThrough relation, and publication() is a BelongsTo.',
    ]);
});

it('refuses a write that a button could not run', function () {
    $issues = new class extends IssueResource
    {
        public function table(Columns $issue): Table
        {
            return Table::make([TextColumn::make($issue->title)])
                ->recordActions([EditAction::make()->saveUsing(fn (Issue $one): bool => $one->saveOrFail()), DeleteAction::make()->deleteUsing(fn (Issue $one): bool => (bool) $one->delete())])
                ->toolbarActions([]);
        }

        public function relationManagers(): array
        {
            return [];
        }

        public function recordSubNavigation(): array
        {
            return [];
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->checkWithSchema([$issues, new ArticleResource, new StaffResource], Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->databaseNotifications()->tenant(Publication::class)->definition()));

    expect(array_map(fn (string $problem): string => str_replace($issues::class, 'It', $problem), $problems))->toBe([
        'It::table() recordActions: [edit] opens the edit page, whose form saves through the resource. Move saveUsing() to It::saveRecord().',
        'It: its Delete buttons share one URL, and deleteUsing() differs between them. Give each the same closure, or the resource a deleteRecord().',
    ]);
});

it('refuses an item that reads what no form around it has', function () {
    $festivals = new class extends Festival\FestivalResource
    {
        public function form(Columns $festival): Form
        {
            return Form::make([
                TextInput::make($festival->title)->required()->hiddenWhen(outerField($festival->notes)->filled()),
                Repeater::make($festival->speakers, Festival\Speaker::class, fn (Columns $speaker): array => [
                    TextInput::make($speaker->name)->requiredWhen(outerField($festival->title)->outer()->filled()),
                    Select::make($speaker->topic)->nullable()->optionsUsing(fn (string $title, string $notes): array => [], outerField($festival->title), outerField($festival->notes)),
                    TextInput::make($speaker->email)->visibleWhen(outerField($festival->speakers)->countGt(1)),
                ]),
            ]);
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->checkWithSchema([$festivals, new Festival\SlotResource, new Festival\CueResource, new Festival\BandResource], Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->filesDisk('local')->definition()));
    $rest = "Take a field of the form that holds the item's list, and add outer() for each form further out.";

    expect(array_map(fn (string $problem): string => str_replace($festivals::class, 'It', $problem), $problems))->toBe([
        "It::form(): TextInput [title] reads [../notes] with outerField(), and no form is that far around it. {$rest}",
        "It::form() Repeater [speakers]: TextInput [name] reads [../../title] with outerField(), and no form is that far around it. {$rest}",
        "It::form() Repeater [speakers]: Select [topic] reads [../notes] with outerField(), and the form around it has no such field. {$rest}",
        "It::form() Repeater [speakers]: TextInput [email] reads [../speakers] with outerField(), and that field holds the item itself. {$rest}",
    ]);
});

it('refuses a copy of items that no repeater holds, or that it leaves out', function () {
    $festivals = new class extends Festival\FestivalResource
    {
        public function table(Columns $festival): Table
        {
            return Table::make([TextColumn::make($festival->title)])->recordActions([
                ReplicateAction::make()
                    ->copiedItems([$festival->slots, $festival->bands, (new Columns(Festival\Slot::class))->cues])
                    ->excludedAttributes([$festival->input('bands')]),
            ]);
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->checkWithSchema([$festivals, new Festival\SlotResource, new Festival\CueResource, new Festival\BandResource], Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->filesDisk('local')->definition()));

    expect(array_map(fn (string $problem): string => str_replace($festivals::class, 'It', $problem), $problems))->toBe([
        'It::table() recordActions: [replicate] both copies [bands] and leaves it out. Name it in copiedItems() or in excludedAttributes().',
        'It::table() recordActions: [replicate] copies the items of [cues], which the create form has no repeater of. Add one, or leave it out of copiedItems().',
    ]);
});

it('refuses two widgets of a name on one page, one that nobody can add, and an ability that nothing answers', function () {
    $resource = new
    /** @extends Halogen\Resource<Post> */
    class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $columns): Form
        {
            return Form::make([]);
        }

        public function table(Columns $columns): Table
        {
            return Table::make([]);
        }

        public function headerWidgets(): array
        {
            return [LatestStories::class, StoryTrend::make()->on(Page::View)->visibleFor('chart'), Byline::make()->on(Page::View, Page::Edit)->visibleFor('viewFee')];
        }

        public function footerWidgets(): array
        {
            return [LatestStories::make()->on(Page::Edit)->hiddenByDefault(), Byline::make()->on(Page::Index)->visibleFor('viewFee')];
        }
    };

    expect(implode("\n", problems(fn () => app(Declarations::class)->check([$resource]))))
        ->toContain('LatestStories and LatestStories are both [latest-stories] on one page')
        ->toContain('LatestStories is hiddenByDefault(), and nobody can add it here. Leave that to a dashboard.')
        ->toContain('StoryTrend asks for the ability [chart], which PostPolicy lacks')
        ->toContain('Byline runs on no record, and PostPolicy::viewFee() takes one');
});

it('lists what no bar fills, no sparkline draws and no card shows', function () {
    $boats = new /** @extends resource<Marina\Boat> */ class extends Resource
    {
        protected string $model = Marina\Boat::class;

        public function form(Columns $boat): Form
        {
            return Form::make([]);
        }

        public function table(Columns $boat): Table
        {
            return Table::make([]);
        }

        public function infolist(Columns $boat): Infolist
        {
            $pier = new Columns(Marina\Pier::class);

            return Infolist::make([
                ProgressEntry::make($boat->weight),
                ProgressEntry::make($boat->id)->maxValue(0)->thresholds([-1 => Color::Danger]),
                ProgressEntry::make($boat->pier_id)->max($pier->berths),
                SparklineEntry::trend($boat->pier->created_at),
                SparklineEntry::loaded('tides', fn (): array => [])->last(3),
                TextEntry::make($boat->name)->peek(),
                TextEntry::relationship($boat->owner->name)->peek(),
                TextEntry::relationship($boat->pier->name)->peekUsing(Marina\Boat::class, fn (Columns $of): array => [$of->name, 'weight']),
            ]);
        }
    };
    $problems = problems(fn (Declarations $declarations) => $declarations->check([$boats, new Marina\PierResource]));

    expect(array_values(array_filter(array_map(fn (string $problem): string => (string) preg_replace('/^.*?::(?=infolist)/s', '', $problem), $problems), fn (string $problem): bool => str_starts_with($problem, 'infolist'))))->toBe([
        'infolist(): ProgressEntry [weight] has nothing that fills its bar: set it with maxValue(), max() or maxUsing().',
        'infolist(): ProgressEntry [id] has a maxValue() that no bar fills at: give it a number above zero.',
        'infolist(): ProgressEntry [id] has a threshold below 0%.',
        'infolist(): ProgressEntry [pier_id]: max() names a column of Halogen\Tests\Fixtures\Marina\Pier, and the bar shows one of Halogen\Tests\Fixtures\Marina\Boat.',
        'infolist(): SparklineEntry [pier_trend_created_at] draws a HasMany, a MorphMany or a relation through a join table, and pier() is a BelongsTo.',
        "infolist(): SparklineEntry [tides] loads its numbers, which per(), last(), sum(), avg(), min() and max() don't change.",
        'infolist(): TextEntry [name] peeks at no related record: peek() and peekUsing() need a column of a relation to one record.',
        "infolist(): TextEntry [owner__name] peeks at a User, and the panel has no resource of it with an infolist, or only one nested under a parent. Give the model's resource an infolist().",
        "infolist(): TextEntry [pier__name] chooses what it peeks at of another model than the related record's.",
        'infolist(): TextEntry [pier__name] peeks at [weight], and Halogen\Tests\Fixtures\Marina\PierResource::infolist() has no such entry.',
    ]);
});

it('keeps the keys of the next and the previous record free on the pages of a record', function (bool $hasNavigation, array $expected) {
    $resource = new class extends Resource
    {
        public static bool $hasNavigation = true;

        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([]);
        }

        public function hasRecordNavigation(): bool
        {
            return self::$hasNavigation;
        }

        public function createHeaderActions(): array
        {
            return [Desk\SyncFeed::using(fn (Definition $action): Definition => $action->keyBindings(KeyBinding::make(Key::J)))];
        }

        public function viewHeaderActions(Columns $columns): array
        {
            return [Desk\Publish::using(fn (Definition $action): Definition => $action->keyBindings(KeyBinding::make(Key::K)))];
        }

        public function editHeaderActions(Columns $columns): array
        {
            return [Desk\Publish::using(fn (Definition $action): Definition => $action->keyBindings(KeyBinding::make(Key::J), KeyBinding::make(Key::K)->alt()))];
        }
    };
    $resource::$hasNavigation = $hasNavigation;
    $found = problems(fn (Declarations $declarations) => $declarations->check([$resource]));

    expect(array_values(array_map(fn (string $problem): string => Str::after($problem, ': '), array_filter($found, fn (string $problem): bool => str_contains($problem, 'binds')))))->toBe($expected);
})->with([
    'which lead there' => [true, [
        "the View page's [publish] binds k, which opens the previous record. Give it another key.",
        "the edit page's [publish] binds j, which opens the next record. Give it another key.",
    ]],
    'which lead nowhere' => [false, []],
]);

it('takes options that are empty for now', function () {
    $repair = new Columns(Repair::class);

    expect(Select::make($repair->title)->options([])->problems())->toBe([])
        ->and(Radio::make($repair->title)->options([])->problems())->toBe([])
        ->and(SelectColumn::make($repair->title)->options([])->problems())->toBe([]);
});
