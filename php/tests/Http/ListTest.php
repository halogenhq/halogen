<?php

declare(strict_types=1);

use Halogen\Http\ListRecords;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\Status;
use Halogen\Tests\PanelTestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(PanelTestCase::class);

/** @return array<string, mixed> */
function listed(string $query): array
{
    return wire(propsOf(get("/admin/posts?{$query}"), 'ResourcesIndexProps'));
}

/** @return list<string> */
function titles(string $query): array
{
    /** @var list<string> */
    return data_get(listed($query), 'records.data.*.title');
}

/** @return array<string, array<string, mixed>> */
function filtersOf(mixed $filters): array
{
    /** @var array<string, array<string, mixed>> */
    return array_column((array) $filters, null, 'name');
}

it('searches every word in one of the searchable columns, and reads a wildcard as itself', function () {
    $grace = user('writer', 'grace@example.com', 'Grace Hopper');
    article(['title' => 'Rust at 100% speed', 'author_id' => $grace->id]);
    article(['title' => 'snake_case names']);
    article(['title' => 'Bang! A note']);
    actingAs(user('editor'));

    expect(titles('search=RUST'))->toBe(['Rust at 100% speed'])
        ->and(titles('search=hopper+rust'))->toBe(['Rust at 100% speed'])
        ->and(titles('search=hopper+snake'))->toBe([])
        ->and(titles('search='.urlencode('"rust at" speed')))->toBe(['Rust at 100% speed'])
        ->and(titles('search='.urlencode('"at rust"')))->toBe([])
        ->and(titles('search=%25'))->toBe(['Rust at 100% speed'])
        ->and(titles('search=_'))->toBe(['snake_case names'])
        ->and(titles('search=!'))->toBe(['Bang! A note'])
        ->and(titles('search='.urlencode("' or 1=1 --")))->toBe([])
        ->and(data_get(listed('search=+rust+'), 'query.search'))->toBe('rust')
        ->and(data_get(listed('search[]=rust'), 'query.search'))->toBeNull()
        ->and(data_get(listed('search=%ff%00rust'), 'query.search'))->toBe('?rust');
});

it('splits a search into words and quoted phrases', function (string $search, array $terms) {
    expect(ListRecords::terms($search))->toBe($terms);
})->with([
    [' rust  release ', ['rust', 'release']],
    ['"rust release" notes', ['rust release', 'notes']],
    ['pre"fix ed" x', ['prefix ed', 'x']],
    ['"unclosed phrase', ['unclosed phrase']],
    ['""', []],
    [implode(' ', range(1, 51)), [implode(' ', range(1, 51))]],
]);

it('sorts by each level in turn, with the records without a value last', function () {
    $zoe = user('writer', 'zoe@example.com', 'zoe');
    $bob = user('writer', 'bob@example.com', 'Bob');
    article(['title' => 'b', 'author_id' => $zoe->id, 'published_at' => '2026-01-01']);
    article(['title' => 'C', 'author_id' => $bob->id]);
    article(['title' => 'a', 'author_id' => $bob->id, 'published_at' => '2026-02-01']);
    actingAs(user('editor'));

    expect(titles('sort=title'))->toBe(['a', 'b', 'C'])
        ->and(titles('sort=-title'))->toBe(['C', 'b', 'a'])
        ->and(titles('sort=published_at'))->toBe(['b', 'a', 'C'])
        ->and(titles('sort=-published_at'))->toBe(['a', 'b', 'C'])
        ->and(titles('sort=author__name,-title'))->toBe(['C', 'a', 'b'])
        ->and(titles('sort=-author__name,title'))->toBe(['b', 'a', 'C'])
        ->and(data_get(listed('sort=-author__name,nope,title,-title,featured,'), 'query.sort'))->toEqual([['name' => 'author__name', 'descending' => true], ['name' => 'title', 'descending' => false]]);
});

it('keeps the query on each page, and leads past the last page to the last', function () {
    foreach (range(1, 12) as $number) {
        article(['title' => sprintf('Post %02d', $number)]);
    }
    article(['title' => 'Other']);
    actingAs(user('editor'));
    $second = listed('search=post&sort=-title&page=2');

    expect(data_get($second, 'records.data.*.title'))->toBe(['Post 02', 'Post 01'])
        ->and(data_get($second, 'records.total'))->toBe(12)
        ->and(data_get($second, 'records.prev_page_url'))->toContain('search=post')->toContain('sort=-title')->toContain('page=1')
        ->and(data_get(listed('search=post&page=99'), 'records.current_page'))->toBe(2)
        ->and(data_get(listed(''), 'query'))->toBe(['cursor' => null, 'filters' => [], 'group' => null, 'page' => null, 'perPage' => null, 'search' => null, 'searchColumns' => [], 'sort' => [], 'tab' => null])
        ->and(data_get(listed('page=2&per_page=7'), 'query.perPage'))->toBe(10)
        ->and(data_get(listed('page=-1&per_page=x'), 'query.page'))->toBeNull();
});

it('filters by what each filter offers, and ignores the rest', function () {
    [$ada, $bob] = [user('writer', 'a@example.com', 'Ada'), user('writer', 'b@example.com', 'Bob')];
    article(['title' => 'one', 'author_id' => $ada->id, 'featured' => true, 'published_at' => now(), 'status' => Status::Published]);
    article(['title' => 'two', 'author_id' => $bob->id, 'status' => Status::InReview]);
    article(['title' => 'three', 'author_id' => $bob->id]);
    actingAs(user('editor'));

    expect(titles('filter[featured]=1'))->toBe(['one'])
        ->and(titles('filter[featured]=false'))->toBe(['two', 'three'])
        ->and(titles('filter[published]=true'))->toBe(['one'])
        ->and(titles('filter[published]=0&filter[status][]=draft'))->toBe(['three'])
        ->and(titles('filter[status][]=draft&filter[status][]=published&filter[status][]=nope'))->toBe(['one', 'three'])
        ->and(titles("filter[author]={$bob->id}"))->toBe(['two', 'three'])
        ->and(titles('filter[author]=__empty'))->toBe([])
        ->and(titles("filter[author]={$bob->id}&search=two"))->toBe(['two']);

    $ignored = listed('filter[featured]=maybe&filter[author]=1%20or%201&filter[status]=nope&filter[title]=one&filter[published][x]=1');
    expect(data_get($ignored, 'query.filters'))->toBe([])->and(data_get($ignored, 'records.total'))->toBe(3)
        ->and(data_get(listed('filter=1'), 'query.filters'))->toBe([])
        ->and(data_get(listed('filter[status][]=draft&filter[status][]=nope&filter[featured]=true'), 'query.filters'))->toBe(['featured' => '1', 'status' => ['draft']]);
});

it('describes the filters, with the related records that the user may choose', function () {
    $ada = user('admin');
    user('former', 'gone@example.com', 'Gone');
    actingAs($ada);
    $props = listed('');
    $table = filtersOf(data_get($props, 'resource.table.filters'));

    expect($table['published'])->toEqual(['component' => 'TernaryFilter', 'name' => 'published', 'label' => 'Published', 'placeholder' => 'Any', 'trueLabel' => 'Published', 'falseLabel' => 'Drafts'])
        ->and($table['status'])->toEqual(['component' => 'SelectFilter', 'name' => 'status', 'label' => 'Status', 'options' => ['draft' => 'Draft', 'in_review' => 'In review', 'published' => 'Published'], 'multiple' => true])
        ->and($table['author'])->toEqual(['component' => 'SelectFilter', 'name' => 'author', 'label' => 'Author', 'relationship' => ['name' => 'author', 'titleAttribute' => 'name'], 'emptyOption' => true])
        ->and(filtersOf($props['filters'])['author']['options'])->toBe([$ada->id => 'Ada Lovelace'])
        ->and(data_get($props, 'resource.table.searchable'))->toBeTrue();

    foreach (range(1, 50) as $number) {
        user('writer', "{$number}@example.com", "Writer {$number}");
    }
    $author = filtersOf(listed('')['filters'])['author'];
    expect($author['options'])->toHaveCount(50)->and($author['searchable'])->toBeTrue();
});

it("neither searches, sorts nor filters by what a user doesn't see", function () {
    $freelancer = user('freelancer');
    article(['title' => 'mine', 'author_id' => $freelancer->id, 'fee' => 120]);
    article(['title' => 'theirs', 'fee' => 990, 'featured' => true]);
    actingAs($freelancer);
    $props = listed('search=990&sort=-fee&filter[paid]=1');

    // The policy shows a fee to its author, so a search over fees would find the others'.
    expect(data_get($props, 'records.data'))->toBe([])
        ->and($props['query'])->toMatchArray(['search' => '990', 'sort' => [], 'filters' => []])
        ->and(collect((array) data_get($props, 'resource.table.columns'))->firstWhere('name', 'fee'))->toMatchArray(['searchable' => false, 'sortable' => false])
        ->and(data_get($props, 'resource.table.filters.*.name'))->toBe(['featured', 'published', 'status', 'author'])
        ->and(titles('sort=-fee'))->toBe(['mine', 'theirs'])
        // This user lists no users, so the filter offers none.
        ->and(filtersOf($props['filters'])['author']['options'])->toBe([]);
});

it('keeps a search and a filter inside the records that the user reaches', function () {
    $freelancer = user('freelancer');
    article(['title' => 'mine', 'author_id' => $freelancer->id]);
    article(['title' => 'hidden']);
    actingAs($freelancer);

    expect(titles('search=hidden'))->toBe([])->and(titles('filter[featured]=0'))->toBe(['mine']);
});

it('searches the options of a select among the related records that the user lists', function () {
    [$ada, $bob] = [user('admin'), user('writer', 'b@example.com', 'bob 50%')];
    $gone = user('former', 'gone@example.com', 'Gone Bob');
    actingAs($ada);

    getJson('/admin/posts/fields/author_id/options')->assertOk()->assertExactJson([['label' => 'Ada Lovelace', 'value' => (string) $ada->id], ['label' => 'bob 50%', 'value' => (string) $bob->id]]);
    getJson('/admin/posts/fields/author_id/options?search=BOB')->assertExactJson([['label' => 'bob 50%', 'value' => (string) $bob->id]]);
    getJson('/admin/posts/fields/author_id/options?search=0%25')->assertJsonCount(1);
    getJson('/admin/posts/fields/author_id/options?search=bob&page=1')->assertJson(['data' => [['label' => 'bob 50%']], 'current_page' => 1, 'last_page' => 1, 'per_page' => 50, 'from' => 1, 'to' => 1, 'total' => 1, 'next_page_url' => null]);
    getJson('/admin/posts/fields/author_id/options?search=bob&page=2')->assertJson(['data' => [], 'current_page' => 2, 'last_page' => 1, 'from' => null, 'to' => null, 'total' => 1]);
    getJson('/admin/posts/fields/author_id/options?page=x')->assertJsonPath('current_page', 1);
    getJson('/admin/posts/fields/title/options')->assertNotFound();
    getJson('/admin/posts/fields/nope/options')->assertNotFound();

    getJson("/admin/posts/filters/author/options?values[]={$bob->id}&values[]={$gone->id}&values[]=x")->assertExactJson([['label' => 'bob 50%', 'value' => (string) $bob->id]]);
    getJson('/admin/posts/filters/author/options?search=ada')->assertJsonCount(1);
    getJson('/admin/posts/filters/status/options')->assertNotFound();

    Session::flush();
    actingAs(user('freelancer', 'f@example.com'));
    getJson('/admin/posts/fields/author_id/options')->assertForbidden();
    getJson('/admin/posts/filters/author/options')->assertForbidden();
    Session::flush();
    actingAs(user('guest-writer', 'g@example.com'));
    getJson('/admin/posts/filters/author/options')->assertForbidden();
});

it('refuses a related record that the options leave out, and keeps the one that the record holds', function () {
    $gone = user('former', 'gone@example.com', 'Gone');
    $held = article(['author_id' => $gone->id]);
    actingAs($ada = user('admin'));

    postJson('/admin/posts', ['title' => 'x', 'author_id' => $gone->id])->assertJsonValidationErrors(['author_id']);
    patchJson("/admin/posts/{$held->id}", ['title' => 'y', 'author_id' => $gone->id])->assertStatus(303);
    patchJson("/admin/posts/{$held->id}", ['author_id' => $ada->id])->assertStatus(303);
    patchJson("/admin/posts/{$held->id}", ['author_id' => $gone->id])->assertStatus(422);
    Session::flush();
    actingAs($freelancer = user('freelancer', 'f@example.com'));
    postJson('/admin/posts', ['title' => 'x', 'author_id' => $freelancer->id])->assertJsonValidationErrors(['author_id']);
    expect(Post::query()->count())->toBe(1);
});
