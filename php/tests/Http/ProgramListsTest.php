<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\QueryOperator;
use Halogen\Schema\SearchMode;
use Halogen\Table\Board;
use Halogen\Table\Calendar;
use Halogen\Table\Count;
use Halogen\Table\CustomFilter;
use Halogen\Table\DateConstraint;
use Halogen\Table\FormFilter;
use Halogen\Table\Group;
use Halogen\Table\Lens;
use Halogen\Table\QueryBuilder;
use Halogen\Table\RelationshipConstraint;
use Halogen\Table\SelectConstraint;
use Halogen\Table\SelectFilter;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextConstraint;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Wire\CommentLine;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\Fixtures\Wire\Shelved;
use Halogen\Tests\Fixtures\Wire\WiredArticleResource;
use Halogen\Tests\WireTestCase;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\travel;

uses(WireTestCase::class);

/** What a list of the articles offers, whose section, issue and time of print stay out of programs' reach once it withholds them. */
class ShelfResource extends ArticleResource
{
    /** @var (Closure(Table, Columns<Article>): Table)|null */
    public static ?Closure $table = null;

    public static bool $withholds = false;

    public static bool $represents = false;

    public static bool $hasLens = false;

    public function table(Columns $article): Table
    {
        $table = Table::make([
            TextColumn::make($article->title)->searchable()->sortable()->summarize(Count::make()),
            TextColumn::make($article->section)->summarize(Count::make()),
        ])->defaultSort($article->title);

        return self::$table === null ? $table : (self::$table)($table, $article);
    }

    public function lenses(Columns $article): array
    {
        return self::$hasLens ? [Lens::make('audit')->table(fn (): Table => Table::make([TextColumn::make($article->title)]))->visibleFor('audit')] : [];
    }

    public function api(Columns $article): ApiAccess
    {
        $access = ApiAccess::read()->update();
        if (self::$represents) {
            return $access->representation(fn (Article $article): CommentLine => new CommentLine($article->id, $article->title));
        }

        return self::$withholds ? $access->withoutFields([$article->section, $article->issue_id, $article->printed_at]) : $access;
    }

    public function ai(Columns $article): AiAccess
    {
        return self::$withholds ? AiAccess::read()->withoutFields([$article->section, $article->issue_id, $article->printed_at]) : AiAccess::read();
    }
}

class ShelfPolicy
{
    public function viewAny(): bool
    {
        return true;
    }

    public function view(Editor $user, Article $article): bool
    {
        return $article->title === 'Borrowing';
    }
}

/**
 * @param  (Closure(Table, Columns<Article>): Table)|null  $table
 */
function shelf(?Closure $table = null, bool $withholds = false, bool $represents = false, bool $hasLens = false): void
{
    [ShelfResource::$table, ShelfResource::$withholds, ShelfResource::$represents, ShelfResource::$hasLens] = [$table, $withholds, $represents, $hasLens];
    app()->instance(WiredArticleResource::class, new ShelfResource);
}

/** Beside "Borrowing", which is news. */
function shelved(Desk $desk, string $title, string $section, ?string $printed = null): Article
{
    return Article::query()->create(['issue_id' => $desk->issue->id, 'author_id' => $desk->ada->id, 'title' => $title, 'section' => $section, 'printed_at' => $printed]);
}

/**
 * @param  array<string, mixed>  $asked
 * @return TestResponse<Response>
 */
function shelfOf(string $token, array $asked = []): TestResponse
{
    return WireTestCase::wire($token, 'GET', '/wire/forge/api/articles?'.http_build_query($asked));
}

/**
 * @param  Columns<Article>  $article
 */
function shelfFilters(Table $table, Columns $article): Table
{
    return $table->filters([
        QueryBuilder::make()->constraints([
            TextConstraint::make($article->title), SelectConstraint::make($article->section)->options(['news' => 'News', 'culture' => 'Culture']),
            DateConstraint::make($article->printed_at), RelationshipConstraint::make($article->issue),
        ]),
        FormFilter::make('shelved', Shelved::class, fn (Columns $input): array => [TextInput::make($input->title)->maxLength(20), TextInput::make($input->section)])
            ->queryUsing(fn (Builder $query, Shelved $shelved) => $query->when($shelved->title, fn (Builder $query) => $query->where('title', $shelved->title))->when($shelved->section, fn (Builder $query) => $query->where('section', $shelved->section))),
        CustomFilter::make('spine', 'Spine', Shelved::class)->queryUsing(fn (Builder $query, Shelved $shelved) => $query->where('title', $shelved->title)),
        CustomFilter::make('section', 'Section', Shelved::class)->queryUsing(fn (Builder $query, Shelved $shelved) => $query->where('section', $shelved->section)),
    ]);
}

/**
 * @param  Columns<Article>  $article
 */
function shelfLayouts(Table $table, Columns $article): Table
{
    return shelfFilters($table, $article)
        ->groups([Group::make($article->section), Group::relationship($article->issue->title), Group::date($article->printed_at)])->defaultGroup($article->section)
        ->board(Board::make($article->section)->columns(['news' => 'News', 'culture' => 'Culture']))->calendar(Calendar::make($article->printed_at));
}

it('keeps the filters, tabs and lenses that the user does not see from programs', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    shelf(fn (Table $table, Columns $article): Table => $table
        ->filters([SelectFilter::make($article->section)->options(['news' => 'News'])->visibleFor('audit')])
        ->tabs([Tab::make('all'), Tab::make('news')->filter($article->section, 'news')->visibleFor('audit')]), hasLens: true);
    $described = fn (): mixed => tool($token, 'describe-resources', ['resource' => 'articles'])->json('result.structuredContent.resources.0');

    Gate::define('audit', fn (): bool => true);
    shelfOf($token, ['filter' => ['section' => 'news'], 'tab' => 'news'])->assertOk();
    shelfOf($token, ['lens' => 'audit'])->assertOk();
    expect($described())->toHaveKeys(['filters', 'lenses'])->and(json_encode($described()))->toContain('"news"');

    Gate::define('audit', fn (): bool => false);
    shelfOf($token, ['filter' => ['section' => 'news']])->assertUnprocessable();
    shelfOf($token, ['tab' => 'news'])->assertUnprocessable()->assertJsonPath('errors.0.detail', "`tab`: These records' list has no tab `news`. The tabs are `all`.");
    shelfOf($token, ['lens' => 'audit'])->assertUnprocessable();
    expect(json_encode($described()))->not->toContain('"news"', 'lenses');
});

it('filters by an object of values, and refuses one that the filter reads in part', function () {
    $desk = new Desk;
    shelved($desk, 'Opera', 'culture');
    shelf(shelfFilters(...));
    $token = WireTestCase::token($desk->ada);
    $rule = fn (string $constraint, QueryOperator $operator, string $value): array => ['constraint' => $constraint, 'operator' => $operator->value, 'value' => $value];

    foreach ([
        ['builder' => [$rule('title', QueryOperator::Contains, 'per')]],
        ['builder' => [['or' => [[$rule('title', QueryOperator::Contains, 'zz')], [$rule('section', QueryOperator::Is, 'culture')]]]]],
        ['shelved' => ['section' => 'culture']],
        ['spine' => ['title' => 'Opera']],
    ] as $filters) {
        shelfOf($token, ['filter' => $filters])->assertOk()->assertJsonPath('data.*.title', ['Opera']);
        tool($token, 'list-records', ['resource' => 'articles', 'filters' => $filters])->assertJsonPath('result.structuredContent.records.*.title', ['Opera']);
    }
    foreach ([
        ['builder' => [$rule('author', QueryOperator::Contains, 'x')]],
        ['builder' => [$rule('title', QueryOperator::IsMin, '1')]],
        ['shelved' => ['section' => 'culture', 'other' => 'x']],
        ['shelved' => ['title' => str_repeat('x', 21)]],
        ['spine' => ['other' => 'x']],
        ['spine' => 'Opera'],
    ] as $filters) {
        $name = array_key_first($filters);
        shelfOf($token, ['filter' => $filters])->assertUnprocessable()->assertJsonPath('errors.0.detail', "`filter[{$name}]`: The filter `{$name}` doesn't take this value.");
    }
    tool($token, 'list-records', ['resource' => 'articles', 'filters' => ['shelved' => ['section' => ['culture']]]])->assertJsonPath('result.isError', true);
    tool($token, 'describe-resources', ['resource' => 'articles'])
        ->assertJsonPath('result.structuredContent.resources.0.filters.properties.shelved.properties.title.maxLength', 20)
        ->assertJsonPath('result.structuredContent.resources.0.filters.properties.spine.properties.title.type', ['string', 'null'])
        ->assertJsonMissingPath('result.structuredContent.resources.0.filters.properties.builder');
});

it('refuses a parameter that no list has, and names it', function () {
    $desk = new Desk;
    shelf();
    $token = WireTestCase::token($desk->ada);
    shelfOf($token, ['per_page' => 10, 'page' => 1, 'locale' => 'vi', 'summaries' => 'true'])->assertOk();
    foreach ([['read' => 'news'], ['read' => ''], ['sort' => ['title']], ['per-page' => 5]] as $asked) {
        $name = array_key_first($asked).(is_array(current($asked)) ? '[]' : '');
        shelfOf($token, $asked)->assertUnprocessable()->assertJsonPath('errors', [['detail' => "`{$name}`: These records' list has no parameter `{$name}`."]]);
    }
});

it('groups and sums up what a program asks it to', function () {
    $desk = new Desk;
    shelved($desk, 'Opera', 'culture');
    shelved($desk, 'Allotments', 'news');
    shelf(fn (Table $table, Columns $article): Table => $table->groups([Group::make($article->section)])->defaultGroup($article->section)->paginated([2]));
    $token = WireTestCase::token($desk->ada);

    shelfOf($token)->assertOk()->assertJsonPath('data.*.title', ['Allotments', 'Borrowing'])->assertJsonMissingPath('groups')->assertJsonMissingPath('summaries');
    $page = shelfOf($token, ['group' => '-section', 'summaries' => 'true', 'per_page' => 2])->assertOk();
    $page->assertJsonPath('data.*.title', ['Allotments', 'Borrowing'])->assertJsonPath('groups.0.key', 'news')->assertJsonPath('groups.0.count', 2)
        ->assertJsonPath('groups.0.summaries.title.count', 2)->assertJsonPath('summaries.all.title.count', 3)->assertJsonPath('summaries.page.title.count', 2);
    shelfOf($token, ['group' => 'section'])->assertJsonMissingPath('groups.0.summaries')->assertJsonMissingPath('summaries');
    shelfOf($token, ['group' => 'title'])->assertUnprocessable();

    $list = tool($token, 'list-records', ['resource' => 'articles', 'group' => 'section', 'summaries' => true]);
    $list->assertJsonPath('result.structuredContent.groups.*.key', ['culture', 'news'])->assertJsonPath('result.structuredContent.summaries.all.section.count', 3);
    tool($token, 'list-records', ['resource' => 'articles', 'cursor' => $list->json('result.structuredContent.next'), 'summaries' => true])
        ->assertJsonPath('result.structuredContent.records.*.title', ['Borrowing'])
        ->assertJsonPath('result.structuredContent.groups.*.key', ['news'])
        ->assertJsonPath('result.structuredContent.summaries.page.title.count', 1);
    tool($token, 'describe-resources', ['resource' => 'articles'])->assertJsonPath('result.structuredContent.resources.0.groups', [['name' => 'section', 'label' => 'Section']]);
});

it('leaves a record that the user may not view out of the groups', function () {
    $desk = new Desk;
    shelved($desk, 'Allotments', 'news');
    shelved($desk, 'Opera', 'culture');
    shelf(fn (Table $table, Columns $article): Table => $table->groups([Group::make($article->section)]), represents: true);
    Gate::policy(Article::class, ShelfPolicy::class);

    shelfOf(WireTestCase::token($desk->ada), ['group' => 'section'])->assertOk()->assertJsonCount(1, 'data')
        ->assertJsonPath('groups', [['count' => 1, 'key' => 'news', 'start' => 0, 'title' => 'news']]);
});

it('counts as far as the list does', function () {
    $desk = new Desk;
    foreach (['Opera', 'Allotments', 'Zinc'] as $title) {
        shelved($desk, $title, 'news');
    }
    shelf(fn (Table $table): Table => $table->countLimit(2));
    $token = WireTestCase::token($desk->ada);

    tool($token, 'list-records', ['resource' => 'articles'])->assertJsonPath('result.structuredContent.count', 2)->assertJsonPath('result.structuredContent.countIsCapped', true);
    tool($token, 'list-records', ['resource' => 'articles', 'search' => 'Zinc'])->assertJsonPath('result.structuredContent.count', 1)->assertJsonPath('result.structuredContent.countIsCapped', false);
});

it('gives a program fifty records at most, whatever a page of the panel holds', function () {
    $desk = new Desk;
    foreach (range(1, 52) as $number) {
        shelved($desk, "Number {$number}", 'news');
    }
    $token = WireTestCase::token($desk->ada);
    foreach ([fn (Table $table): Table => $table->withoutPagination(), fn (Table $table): Table => $table->paginated([100, 200])] as $table) {
        shelf($table);
        shelfOf($token, ['per_page' => 100])->assertOk()->assertJsonCount(50, 'data');
    }
});

it('searches nothing that the resource withholds from programs, in any way of searching', function (Closure $mode) {
    if (DB::getDriverName() === 'pgsql') {
        DB::statement("create or replace function immutable_unaccent(text) returns text language sql immutable as \$\$ select public.unaccent('public.unaccent', \$1) \$\$");
    }
    $desk = new Desk;
    shelved($desk, 'Opera', 'culture');
    $token = WireTestCase::token($desk->ada);
    shelf(function (Table $table, Columns $article) use ($mode): Table {
        $searched = $mode($table->searchable([$article->section]));

        return $searched instanceof Table ? $searched : $table;
    }, withholds: true);

    shelfOf($token, ['search' => 'culture'])->assertOk()->assertJsonPath('data', []);
    shelfOf($token, ['search' => 'opera'])->assertOk()->assertJsonPath('data.*.title', ['Opera']);
    tool($token, 'list-records', ['resource' => 'articles', 'search' => 'culture'])->assertJsonPath('result.structuredContent.records', []);
})->with([
    'each word' => [fn (Table $table): Table => $table],
    'the full text' => [fn (Table $table): Table => $table->searchMode(SearchMode::FullText)],
    'trigrams' => [fn (Table $table): Table => $table->searchMode(SearchMode::Trigram)],
    'an engine' => [fn (Table $table): Table => $table->searchEngine(fn (string $search): array => Article::query()->where('section', $search)->get()->map(fn (Article $article): int => $article->id)->all())],
    'the host' => [fn (Table $table): Table => $table->searchUsing(fn (Builder $query, string $search) => $query->where('section', $search))],
]);

it('tells nothing of a withheld field by a group, a sum, a filter, a board or a calendar', function () {
    $desk = new Desk;
    $opera = shelved($desk, 'Opera', 'culture', '2026-06-01 10:00');
    shelf(shelfLayouts(...), withholds: true);
    $token = WireTestCase::token($desk->ada);
    $is = QueryOperator::Is->value;

    $all = [
        ['group' => 'section'], ['group' => 'issue__title'], ['group' => 'printed_at'],
        ['filter' => ['builder' => [['constraint' => 'section', 'operator' => $is, 'value' => 'culture']]]],
        ['filter' => ['builder' => [['constraint' => 'printed_at', 'operator' => QueryOperator::IsAfter->value, 'value' => '2026-01-01']]]],
        ['filter' => ['builder' => [['constraint' => 'issue', 'operator' => QueryOperator::IsFilled->value]]]],
        ['filter' => ['shelved' => ['section' => 'culture']]],
        ['filter' => ['section' => ['section' => 'culture']]],
    ];
    foreach ($all as $asked) {
        shelfOf($token, $asked)->assertUnprocessable();
    }
    foreach (['layout' => 'board', 'calendar' => 'month', 'date' => '2026-06-01'] as $name => $value) {
        shelfOf($token, [$name => $value])->assertUnprocessable();
    }
    $page = shelfOf($token, ['summaries' => 'true'])->assertOk();
    $page->assertJsonPath('data.*.title', ['Borrowing', 'Opera'])->assertJsonMissingPath('summaries.all.section');
    expect($page->json('data.1'))->toBe(['id' => $opera->id, 'title' => 'Opera']);
    $described = tool($token, 'describe-resources', ['resource' => 'articles'])->assertJsonPath('result.structuredContent.resources.0.groups', []);
    $described->assertJsonMissingPath('result.structuredContent.resources.0.filters.properties.section')->assertJsonMissingPath('result.structuredContent.resources.0.filters.properties.shelved.properties.section')
        ->assertJsonStructure(['result' => ['structuredContent' => ['resources' => [['filters' => ['properties' => ['shelved' => ['properties' => ['title']]]]]]]]]);

    shelf(shelfLayouts(...));
    travel(61)->seconds();
    foreach ($all as $asked) {
        shelfOf($token, $asked)->assertOk();
    }
});

it('keeps the pages\' own writes and saved views from a token', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    foreach ([['POST', 'reorderings'], ['PATCH', "{$desk->article->id}/columns/title"], ['POST', 'saved-views'], ['PATCH', 'saved-views/1'], ['DELETE', 'saved-views/1']] as [$method, $path]) {
        expect(WireTestCase::wire($token, $method, "/wire/forge/articles/{$path}", ['keys' => [$desk->article->id], 'value' => 'X', 'name' => 'Mine'])->status())->toBeIn([401, 404, 405])
            ->and(WireTestCase::wire($token, $method, "/wire/forge/api/articles/{$path}")->status())->toBeIn([404, 405]);
        travel(61)->seconds();
    }
    expect($desk->article->refresh()->title)->toBe('Borrowing')->and(ActivityLogEntry::query()->whereNot('event', 'access_token_created')->count())->toBe(0)->and(Issue::query()->count())->toBe(2);
});
