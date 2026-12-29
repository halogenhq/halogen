<?php

declare(strict_types=1);

use Halogen\Tests\DeskTestCase;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Pagination\Cursor;
use Illuminate\Support\Facades\Crypt;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;

uses(DeskTestCase::class);

/** @return array<string, mixed> */
function desk(string $list, string $query = ''): array
{
    return wire(propsOf(get("/desk/{$list}?{$query}"), 'ResourcesIndexProps'));
}

/** @return list<string> */
function archived(string $query = ''): array
{
    /** @var list<string> */
    return data_get(desk('archive', $query), 'records.data.*.title');
}

function comments(Post $post, int $count): void
{
    foreach (range(1, $count) as $_) {
        Comment::query()->forceCreate(['post_id' => $post->id, 'body' => 'Well said.']);
    }
}

it('shows what the database and PHP compute of a record', function () {
    $post = article(['title' => 'Rust', 'settings' => ['one', 'two'], 'created_at' => '2026-03-01']);
    $quiet = article(['title' => 'Go', 'featured' => true]);
    comments($post, 2);
    Comment::query()->orderBy('id')->limit(1)->update(['created_at' => '2026-03-05 09:30:00']);
    Comment::query()->orderByDesc('id')->limit(1)->update(['created_at' => '2026-03-02 08:00:00']);
    $ids = Comment::query()->orderBy('id')->pluck('id')->all();
    actingAs(user());
    [$first, $second] = (array) data_get(desk('archive'), 'records.data');

    expect($first)->toEqual([
        'id' => $post->id, 'title' => 'Rust', 'status' => 'draft', 'settings' => ['one', 'two'], 'byline' => 'Rust, 2026', 'pay' => 'Unpaid',
        'comments_count' => 2, 'comments_sum_id' => array_sum($ids), 'comments_avg_id' => array_sum($ids) / 2, 'comments_exists' => true,
        'comments_max_created_at' => '2026-03-05T09:30:00.000000Z', 'comments_min_id' => $ids[0],
        'author__email' => $post->author?->email, '$cells' => ['title' => ['url' => "/blog/{$post->id}"]],
    ])->and($second)->toMatchArray(['comments_count' => 0, 'comments_sum_id' => 0, 'comments_avg_id' => null, 'comments_exists' => false, 'comments_max_created_at' => null, 'comments_min_id' => null])
        // A featured post's URL runs a script.
        ->and($second)->not->toHaveKey('$cells')
        ->and($quiet->featured)->toBeTrue();
});

it('sorts by a count and by the columns behind a computed one', function () {
    comments(article(['title' => 'b', 'status' => 'published']), 1);
    comments(article(['title' => 'c', 'status' => 'draft']), 2);
    article(['title' => 'a', 'status' => 'published']);
    actingAs(user());

    expect(archived('sort=comments_count'))->toBe(['a', 'b', 'c'])
        ->and(archived('sort=-comments_count'))->toBe(['c', 'b', 'a'])
        ->and(archived('sort=byline'))->toBe(['c', 'a', 'b'])
        ->and(archived('sort=comments_sum_id'))->toBe(['c', 'b', 'a']);
});

it('searches the columns that no column shows, and names them', function () {
    $post = article(['title' => 'Rust', 'author_id' => user('writer', 'grace@example.com', 'Grace Hopper')->id]);
    article(['title' => 'Go', 'fee' => 7777]);
    actingAs(user());
    $props = desk('archive', 'search=hopper');

    expect(data_get($props, 'records.data.*.title'))->toBe(['Rust'])
        ->and(data_get($props, 'resource.table.searchLabels'))->toBe(['Byline', 'Id', 'Author name'])
        ->and(archived("search={$post->id}"))->toContain('Rust')
        ->and(archived('search=rust'))->toBe(['Rust'])
        // The user sees the fees of their own posts alone.
        ->and(archived('search=7777'))->toBe([]);
});

it('keeps what the policy decides on each record out of the descriptions, the sorts, the tabs and the filters', function () {
    $ada = user();
    article(['fee' => 90, 'author_id' => $ada->id]);
    article(['title' => 'Go', 'fee' => 120]);
    actingAs($ada);
    $props = desk('archive', 'sort=pay&tab=unpaid&filter[paid]=1');
    $columns = array_column((array) data_get($props, 'resource.table.columns'), null, 'name');

    expect(array_column((array) data_get($props, 'records.data'), 'fee'))->toBe(['90.00'])
        ->and($columns['pay'])->not->toHaveKey('description')
        ->and($columns['title'])->toHaveKey('description')
        ->and(data_get($columns, 'pay.sortable'))->toBeFalse()
        ->and($columns)->not->toHaveKey('featured')
        ->and(data_get($props, 'resource.table.tabs.*.name'))->toBe(['all', 'drafts', 'unpublished', 'discussed'])
        ->and(data_get($props, 'query.tab'))->toBe('all')
        ->and(data_get($props, 'query.sort.*.name'))->toBe(['title', 'id'])
        ->and(filtersOf(data_get($props, 'resource.table.filters')))->not->toHaveKey('paid');
});

it('keeps the records of a tab, and counts each tab under its own conditions', function () {
    comments(article(['title' => 'Draft']), 1);
    article(['title' => 'Pinned', 'status' => 'published']);
    article(['title' => 'Reviewed', 'status' => 'in_review']);
    article(['title' => 'Scheduled', 'status' => 'in_review', 'published_at' => '2030-01-01']);
    actingAs(user());

    expect(archived('tab=drafts'))->toBe(['Draft'])
        ->and(archived('tab=unpublished'))->toBe(['Reviewed', 'Draft'])
        ->and(archived('tab=discussed'))->toBe(['Pinned', 'Draft'])
        ->and(data_get(desk('archive', 'tab=nothing'), 'query.tab'))->toBe('all')
        ->and(data_get(desk('archive', 'filter[tab]=drafts'), 'query.tab'))->toBe('all');

    $props = desk('archive', 'tab=drafts&search=nothing');
    expect($props)->not->toHaveKey('tabCounts')
        ->and(data_get($props, 'resource.table.tabs.1'))->toEqual(['name' => 'drafts', 'label' => 'Drafts', 'icon' => 'pencil', 'badgeCount' => true, 'badgeColor' => 'warning']);

    DB::enableQueryLog();
    $partial = get('/desk/archive?tab=drafts&search=nothing', [
        'X-Inertia' => 'true', 'X-Inertia-Version' => version('desk'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'tabCounts',
    ])->assertOk()->json('props.tabCounts');
    expect($partial)->toEqual(['all' => 4, 'drafts' => 1, 'discussed' => 2])
        ->and(array_filter(array_column(DB::getQueryLog(), 'query'), fn (string $sql): bool => str_contains($sql, 'count(')))->toHaveCount(1);
});

it('reports a count that fails and leaves it out', function (string $prop, string $list, mixed $shown) {
    Exceptions::fake();
    actingAs(user('admin'));
    Post::addGlobalScope('down', fn () => throw new RuntimeException('The posts are down.'));

    get("/desk/{$list}", ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => $prop])
        ->assertOk()->assertJsonPath("props.{$prop}", $shown);
    Exceptions::assertReported(RuntimeException::class);
})->with([
    'the badge of an action' => ['actionBadges', 'stories', []],
    'the counts of the tabs' => ['tabCounts', 'archive', null],
])->after(fn () => Post::clearBootedModels());

it('keeps the records of a range of days or of minutes, in the time zone of the application', function () {
    article(['title' => 'Eve', 'published_at' => '2026-01-01 23:59:59', 'created_at' => '2026-01-01 00:00:00']);
    article(['title' => 'Midnight', 'published_at' => '2026-01-02 00:00:00', 'created_at' => '2026-01-02 00:00:00']);
    article(['title' => 'Noon', 'published_at' => '2026-01-02 12:30:45', 'created_at' => '2026-01-03 00:00:00']);
    article(['title' => 'Unset', 'created_at' => '2026-01-04 00:00:00']);
    actingAs(user());
    $kept = fn (string $range, string $filter = 'published_at'): array => archived("sort=title&per_page=3&filter[{$filter}]=".urlencode($range));

    expect($kept('2026-01-01..2026-01-01'))->toBe(['Eve'])
        ->and($kept('2026-01-02..'))->toBe(['Midnight', 'Noon'])
        ->and($kept('..2026-01-01'))->toBe(['Eve'])
        ->and($kept('2026-01-02T00:00..2026-01-02T12:30'))->toBe(['Midnight', 'Noon'])
        ->and($kept('2026-01-02T12:31..'))->toBe([])
        ->and($kept('2026-01-02..2026-01-03', 'created_at'))->toBe(['Midnight', 'Noon']);

    foreach (['..', '2026-02-30..', 'soon..', '2026-01-02', '2026-01-02..2026-01-03..'] as $range) {
        expect(data_get(desk('archive', 'filter[published_at]='.urlencode($range)), 'query.filters'))->toBe([]);
    }
    // A filter of days takes no time.
    expect(data_get(desk('archive', 'filter[created_at]=2026-01-02T10:00..'), 'query.filters'))->toBe([]);
});

it('keeps the records of a query, in parentheses of its own', function () {
    comments(article(['title' => 'Rust', 'fee' => 50]), 1);
    article(['title' => 'Pinned', 'fee' => 200]);
    article(['title' => 'Go', 'fee' => 200]);
    actingAs(user());

    expect(archived('filter[discussed]=1'))->toBe(['Rust', 'Pinned'])
        ->and(archived('filter[discussed]=true&filter[long]=1'))->toBe(['Pinned'])
        ->and(archived('filter[discussed]=false'))->toHaveCount(3)
        ->and(archived('filter[long]=false'))->toBe(['Rust'])
        ->and(archived('filter[section][]=rust&filter[section][]=go'))->toBe(['Rust', 'Go'])
        // One that the filter doesn't offer never reaches the query.
        ->and(archived('filter[section][]=go&filter[section][]=pinned'))->toBe(['Go'])
        ->and(data_get(desk('archive', 'filter[section]=pinned'), 'query.filters'))->toBe([]);
});

it('finds the options of a query filter on the server, and labels the chosen ones', function () {
    actingAs(user());
    $options = '/desk/archive/filters/section/options';

    getJson("{$options}?search=ru")->assertExactJson([['label' => 'Rust', 'value' => 'rust']]);
    getJson($options)->assertJsonCount(2);
    getJson("{$options}?values[]=go&values[]=pinned")->assertExactJson([['label' => 'Go', 'value' => 'go']]);
    getJson('/desk/archive/filters/discussed/options')->assertNotFound();
    Session::flush();
    actingAs(user('guest-writer', 'guest@example.com'));
    getJson("{$options}?search=ru")->assertForbidden();
});

it('describes and applies the sizes, the poll and the empty state of a list', function () {
    foreach (['a', 'b', 'c', 'd'] as $title) {
        article(['title' => $title]);
    }
    actingAs(user('admin'));
    $props = desk('archive', 'per_page=7');

    expect(data_get($props, 'resource.table'))->toMatchArray([
        'paginationPageOptions' => [2, 3], 'defaultPaginationPageOption' => 3, 'maxSelectableRecords' => 3, 'selectCurrentPageOnly' => true, 'pollingInterval' => 30000, 'pollingToggle' => true,
        'emptyStateHeading' => 'Nothing here yet', 'emptyStateDescription' => 'Published posts end up here.', 'emptyStateIcon' => 'archive', 'defaultTab' => 'all',
    ])
        ->and(data_get($props, 'query.perPage'))->toBe(3)
        ->and(data_get($props, 'records.data.*.title'))->toBe(['d', 'c', 'b'])
        ->and(data_get($props, 'records'))->not->toHaveKey('total')
        ->and(data_get($props, 'records.next_page_url'))->toContain('page=2')
        ->and(data_get(desk('archive', 'page=2'), 'records.next_page_url'))->toBeNull();

    from('/desk/archive')->post('/desk/archive/bulk-actions/delete', ['all' => true, 'input' => []], ['X-Inertia' => 'true']);
    expect(toasted()['status'])->toBe('danger')->and(Post::query()->count())->toBe(4);
});

it('offers an action of the header in an empty list', function () {
    actingAs(user('admin'));

    expect(data_get(desk('stories'), 'resource.table.emptyStateActions'))->toBe(['sync-feed'])
        ->and(data_get(desk('archive'), 'resource.table'))->not->toHaveKey('emptyStateActions');
});

it('pages by cursor through each order, both ways', function (string $sort, array $titles) {
    $zoe = user('writer', 'zoe@example.com', 'Zoe');
    $bob = user('writer', 'bob@example.com', 'Bob');
    foreach (['a' => ['draft', $zoe], 'b' => ['published', $bob], 'c' => ['draft', $bob], 'd' => ['published', $zoe], 'e' => ['draft', $zoe]] as $title => [$status, $author]) {
        article(['title' => $title, 'status' => $status, 'author_id' => $author->id]);
    }
    actingAs(user());

    $read = $back = [];
    $props = desk('feed', $query = "sort={$sort}&per_page=2");
    expect($props)->not->toHaveKey('records.total')->and(data_get($props, 'query'))->toMatchArray(['cursor' => null, 'page' => null]);
    while (true) {
        $read[] = data_get($props, 'records.data.*.title');
        $next = data_get($props, 'records.next_cursor');
        if (! is_string($next)) {
            break;
        }
        expect(data_get($props, 'records.next_page_url'))->toContain('cursor='.urlencode($next));
        $props = desk('feed', "{$query}&cursor=".urlencode($next));
        expect(data_get($props, 'query.cursor'))->toBe($next);
    }
    while (is_string($previous = data_get($props, 'records.prev_cursor'))) {
        $props = desk('feed', "{$query}&cursor=".urlencode($previous));
        $back[] = data_get($props, 'records.data.*.title');
    }

    expect(collect($read)->flatten()->all())->toBe($titles)->and(array_reverse($back))->toBe(array_slice($read, 0, -1));
})->with([
    'its default' => ['', ['d', 'b', 'e', 'c', 'a']],
    'a column' => ['status', ['a', 'c', 'e', 'b', 'd']],
    'a related column' => ['author__name', ['b', 'c', 'a', 'd', 'e']],
    'two levels' => ['-status,author__name', ['b', 'd', 'c', 'a', 'e']],
]);

it('reads a cursor that it did not write for the order as the first page', function () {
    foreach (['a', 'b', 'c'] as $title) {
        article(['title' => $title]);
    }
    actingAs(user());
    $first = ['c', 'b'];
    $next = data_get(desk('feed'), 'records.next_cursor');
    assert(is_string($next));
    $forged = [
        (new Cursor(['halogen_sort_0' => 'draft', 'halogen_sort_key' => 2]))->encode(),
        Crypt::encryptString('something else'),
        'nonsense',
    ];

    expect(data_get(desk('feed', "cursor={$next}"), 'records.data.*.title'))->toBe(['a'])
        ->and(data_get(desk('feed', "cursor={$next}&sort=status"), 'records.data.*.title'))->toBe(['a', 'b']);
    foreach ($forged as $cursor) {
        $props = desk('feed', 'cursor='.urlencode($cursor));
        expect(data_get($props, 'records.data.*.title'))->toBe($first)->and(data_get($props, 'query.cursor'))->toBeNull();
    }
});

it('looks for a whole search where the table does not split it', function () {
    article(['title' => 'Rust in production']);
    actingAs(user());

    expect(data_get(desk('feed', 'search=in+production'), 'records.data.*.title'))->toBe(['Rust in production'])
        ->and(data_get(desk('feed', 'search=production+rust'), 'records.data'))->toBe([]);
});
