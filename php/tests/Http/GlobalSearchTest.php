<?php

declare(strict_types=1);

use Halogen\GlobalSearch\PaletteProblems;
use Halogen\Panel;
use Halogen\Schema\GlobalSearchResult;
use Halogen\Testing\FakeGlobalSearchProvider;
use Halogen\Tests\FinderTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Finder\HelpCenter;
use Halogen\Tests\Fixtures\Finder\PostResource;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;

uses(FinderTestCase::class);

/** @return list<array<string, mixed>> */
function palette(string $search): array
{
    /** @var list<array<string, mixed>> */
    return getJson('/finder/global-search?'.http_build_query(['search' => $search]))->assertOk()->assertHeader('Cache-Control', 'no-store, private')->json();
}

/** @return list<string> */
function found(string $search): array
{
    /** @var list<string> */
    return data_get(palette($search), '*.results.*.title');
}

it('shows what it found of each resource with the pages that the user opens', function () {
    $grace = user('writer', 'grace@example.com', 'Grace Hopper');
    $post = article(['title' => 'Rust in production', 'author_id' => $grace->id]);
    actingAs(user('admin'));

    expect(palette(' hopper  rust '))->toEqual([[
        'label' => 'Posts',
        'resource' => 'posts',
        'results' => [[
            'actions' => [
                ['label' => 'Write another', 'name' => 'write-another', 'openUrlInNewTab' => true, 'url' => '/finder/posts/create'],
                ['label' => 'Feature', 'name' => 'feature', 'url' => '/finder/feature'],
            ],
            'details' => [['label' => 'Author', 'value' => 'Grace Hopper']],
            'title' => 'Rust in production',
            'url' => "http://localhost/finder/posts/{$post->id}/edit",
        ]],
    ]])
        // A person's whole name is one term, and a simple resource opens in a modal of its list.
        ->and(palette('Grace Hopper')[0])->toMatchArray(['resource' => 'people', 'results' => [['title' => "user {$grace->id}", 'url' => "http://localhost/finder/people?edit={$grace->id}"]]])
        ->and(array_column(palette('Hopper Grace'), 'resource'))->toBe(['posts']);
});

it('finds nothing that the user\'s lists keep from them', function () {
    article(['title' => 'Embargoed']);
    article(['title' => 'Paid', 'fee' => 7777]);
    actingAs(user('admin'));
    expect(found('Embargoed'))->toBe([])->and(found('paid'))->toBe(['Paid']);
    // The policy decides on each record who sees the fee, so no search by it tells.
    expect(found('7777'))->toBe([]);

    Session::invalidate();
    actingAs(user('guest-writer', 'guest@example.com'));
    expect(found('paid'))->toBe([])->and(found('Ada'))->toBe([]);
});

it('leaves out a record that the user can\'t open, and an action that they can\'t run', function () {
    $post = article(['title' => 'Rust']);
    actingAs(user('proofreader'));
    expect(array_column(palette('Ada'), 'resource'))->toBe(['posts'])->and(array_column((array) data_get(palette('rust'), '0.results.0.actions'), 'name'))->toBe(['write-another'])
        ->and(data_get(palette('rust'), '0.results.0.url'))->toBe("http://localhost/finder/posts/{$post->id}");
});

it('leads a result to a filtered list', function () {
    article(['title' => 'Gathered']);
    actingAs(user());
    expect(data_get(palette('Gathered'), '0.results.0.url'))->toBe('http://localhost/finder/posts?'.http_build_query(['filter' => ['title' => 'Gathered']]));
});

it('drops and reports a result that leads to a script', function () {
    Exceptions::fake();
    article(['title' => 'Trapped']);
    article(['title' => 'Moved']);
    actingAs(user());
    expect(found('Trapped'))->toBe([])->and(data_get(palette('Moved'), '0.results.0.url'))->toBe('/blog/moved')
        ->and(palette('help'))->toEqual([['label' => 'Help center', 'provider' => 'help-center', 'results' => [['title' => 'Writing a post', 'url' => '/help/posts']]]]);
    Exceptions::assertReported(LogicException::class);
    Exceptions::assertReportedCount(2);
});

it('leads a record without a page to the URL of its own', function () {
    PostResource::$hasPages = false;
    article(['title' => 'Moved']);
    article(['title' => 'Moved away']);
    actingAs(user());
    expect(data_get(palette('moved'), '0.results.*.url'))->toBe(['/blog/moved']);

    Session::invalidate();
    actingAs(user('guest-writer', 'guest@example.com'));
    expect(palette('moved'))->toBe([]);
})->after(fn () => PostResource::$hasPages = true);

it('finds a record whatever the case and the accents of its title and of the search', function (string $search) {
    article(['title' => 'Phở Đặc Biệt at Søren’s']);
    article(['title' => 'Coffee']);
    actingAs(user());

    expect(found($search))->toBe(['Phở Đặc Biệt at Søren’s']);
})->with(['pho dac biet', 'ĐẶC PHỞ', "Pho\u{031B}\u{0309}", 'SOREN']);

it('shows the last records, up to the limit', function () {
    foreach (['one', 'two', 'three', 'four'] as $title) {
        article(['title' => "Part {$title}"]);
    }
    actingAs(user());
    expect(found('part'))->toBe(['Part four', 'Part three', 'Part two']);
});

it('ranks a whole match first, then a text that starts with the search, and folds both, where the resource asks for it', function () {
    foreach (['Đa Nang', 'Da Nang on foot', 'Eating in Da Nang'] as $title) {
        article(['title' => $title]);
    }
    actingAs(user());
    expect(found('da nang'))->toBe(['Eating in Da Nang', 'Da Nang on foot', 'Đa Nang']);

    PostResource::$ranksResults = true;
    expect(found('da nang'))->toBe(['Đa Nang', 'Da Nang on foot', 'Eating in Da Nang'])
        ->and(found('  "da nang" '))->toBe(['Đa Nang', 'Da Nang on foot', 'Eating in Da Nang'])
        // No text holds the words in this order.
        ->and(found('nang da'))->toBe(['Eating in Da Nang', 'Da Nang on foot', 'Đa Nang']);

    article(['title' => 'By her', 'author_id' => user(email: 'nang@example.com', name: 'Da Nang')->id]);
    article(['title' => 'Da Nang by night']);
    expect(found('da nang'))->toBe(['By her', 'Đa Nang', 'Da Nang by night']);
})->after(fn () => PostResource::$ranksResults = false);

it('keeps the order that a query of the host asks for', function () {
    [$byron, $ada, $zed] = array_map(fn (string $name): User => user(email: "{$name}@example.com", name: $name), ['Ada Byron', 'Ada', 'Zed Ada']);
    actingAs(user('admin', 'reader@example.com', 'Reader'));

    expect(found('ada'))->toBe(["user {$zed->id}", "user {$byron->id}", "user {$ada->id}"]);
});

it('leads to every match on a tab that keeps them all, where the list finds the same records', function () {
    foreach (range(1, 11) as $at) {
        user(email: "ada{$at}@example.com", name: "Ada Ng {$at}");
    }
    actingAs(user('admin', 'reader@example.com', 'Reader'));

    expect(data_get(palette('ada'), '0.allResultsUrl'))->toBe('http://localhost/finder/people?search=ada&tab=all')
        ->and(data_get(palette('ada ng 1'), '0'))->not->toHaveKey('allResultsUrl')
        // The list looks for each word.
        ->and(data_get(palette('ada ng'), '0.results'))->toHaveCount(10)
        ->and(data_get(palette('ada ng'), '0'))->not->toHaveKey('allResultsUrl');
});

it('asks nothing of the database for an empty search, and cuts a long one', function () {
    actingAs(user());
    HelpCenter::$searches = [];
    getJson('/finder/global-search')->assertExactJson([]);
    getJson('/finder/global-search?search[]=x')->assertExactJson([]);
    expect(palette("  \0 "))->toBe([])->and(HelpCenter::$searches)->toBe([]);
    palette(str_repeat('é', 1_200));
    expect(HelpCenter::$searches)->toBe([str_repeat('é', 1_000)]);

    // Many words are one phrase, not a condition for each.
    DB::enableQueryLog();
    palette(implode(' ', range(1, 80)));
    $searched = collect(DB::getQueryLog())->pluck('query')->first(fn (mixed $sql): bool => is_string($sql) && str_contains($sql, 'posts'));
    expect(substr_count(is_string($searched) ? str_replace('`', '"', $searched) : '', '"title"'))->toBe(2);
});

it('takes sixty searches a minute of a user', function () {
    actingAs(user());
    foreach (range(1, 60) as $_) {
        getJson('/finder/global-search')->assertOk();
    }
    getJson('/finder/global-search')->assertTooManyRequests()->assertHeader('Retry-After');
    Session::invalidate();
    actingAs(user(email: 'grace@example.com'));
    getJson('/finder/global-search')->assertOk();
});

it('tells the palette how to search, and guests nothing', function () {
    getJson('/finder/global-search?search=rust')->assertUnauthorized();
    actingAs(user());
    expect(data_get(wire(propsOf(get('/finder/posts'), 'ResourcesIndexProps')), 'panel.globalSearch'))->toBe(['debounce' => 200, 'keyBindings' => 'mod+k /']);
    expect(data_get(wire(propsOf(get('/admin/posts'), 'ResourcesIndexProps')), 'panel.globalSearch'))->toBeNull();
});

it('reads the groups in a test', function () {
    article(['title' => 'Rust']);
    actingAs(user());
    /** @var FinderTestCase $this */
    $groups = $this->panel('finder')->globalSearch('rust');
    expect($groups[0]->results[0])->toBeInstanceOf(GlobalSearchResult::class)->and($groups[0]->results[0]->title)->toBe('Rust');
});

it('refuses providers without a search or an ID of their own', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->withoutGlobalSearch()->globalSearchProviders([HelpCenter::class, HelpCenter::class]);

    expect(PaletteProblems::of($panel->definition(), app()))->toBe([
        'globalSearchProviders() search in a panel that is withoutGlobalSearch(): drop one of the two.',
        HelpCenter::class.' and '.HelpCenter::class.' both have the ID [help-center]. Give each its own.',
    ]);
});

it('searches a fake in the place of a provider', function () {
    /** @var FinderTestCase $this */
    $help = FakeGlobalSearchProvider::make('help', 'Help')->result('Refunds', '/help/refunds')->result('Returns', '/help/returns');
    app()->instance(HelpCenter::class, $help);
    actingAs(user('admin'));
    $help->assertNothingSearched();

    $this->assertGlobalSearchProviderResults($this->panel('finder')->globalSearch(' money back '), 'help', 'Refunds', 'Returns');
    $help->assertSearched('money back');
    expect($help->searches())->toBe(['money back']);
});
