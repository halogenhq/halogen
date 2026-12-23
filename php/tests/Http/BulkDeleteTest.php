<?php

declare(strict_types=1);

use Halogen\Events\RecordDeleted;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\PanelTestCase;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertDatabaseCount;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\postJson;

uses(PanelTestCase::class);

/**
 * @param  array<string, mixed>  $selection
 * @return TestResponse<Symfony\Component\HttpFoundation\Response>
 */
function bulkDelete(array $selection, string $query = ''): TestResponse
{
    return from('/admin/posts?page=1')->json('POST', "/admin/posts/bulk-actions/delete{$query}", [...$selection, 'input' => []], ['Accept' => 'text/html', 'X-Inertia' => 'true']);
}

/** @return array<string, mixed> */
function toasted(): array
{
    $toasts = Session::get('inertia.flash_data.toasts');
    expect($toasts)->toBeArray()->toHaveCount(1);
    Session::forget('inertia.flash_data');

    /** @var array<string, mixed> */
    return is_array($toasts) ? $toasts[0] : [];
}

/** @return list<string> */
function keysOf(Post ...$posts): array
{
    return array_values(array_map(fn (Post $post): string => (string) $post->id, $posts));
}

it('offers the delete of the records that the policy lets go', function () {
    $post = article();
    actingAs(user('admin'));
    $props = wire(propsOf(get('/admin/posts'), 'ResourcesIndexProps'));
    expect(data_get($props, 'resource.table.toolbarActions'))->toEqual([['label' => 'Delete', 'name' => 'delete', 'requiresConfirmation' => true, 'color' => 'danger', 'icon' => 'trash', 'modalWidth' => 'md', 'deselectRecordsAfterCompletion' => true]])
        ->and($props['bulkActions'])->toBe([$post->id => ['delete']]);

    Session::flush();
    actingAs(user('editor', 'editor@example.com'));
    expect(wire(propsOf(get('/admin/posts'), 'ResourcesIndexProps'))['bulkActions'])->toBe([]);
});

it('deletes the selection', function () {
    Event::fake([RecordDeleted::class]);
    [$one, $two, $kept] = [article(), article(), article()];
    actingAs(user('admin'));

    bulkDelete(['keys' => [...keysOf($one, $two), (string) $one->id]])->assertStatus(302)->assertRedirect('/admin/posts?page=1');
    expect(toasted())->toBe(['status' => 'success', 'title' => 'Deleted 2.'])->and(Post::query()->pluck('id')->all())->toBe([$kept->id]);
    Event::assertDispatchedTimes(RecordDeleted::class, 2);
});

it('leaves what the policy, another record or the reach of the user keeps, and says why', function () {
    Schema::enableForeignKeyConstraints();
    Gate::before(fn ($user, string $ability, array $arguments): ?Response => $ability === 'delete' && ($arguments[0] ?? null) instanceof Post && $arguments[0]->featured
        ? Response::deny('Unfeature it first.') : null);
    $posts = array_map(fn (int $number): Post => article(['title' => "Post {$number}", 'featured' => $number <= 5]), range(1, 7));
    Comment::query()->forceCreate(['post_id' => $posts[5]->id, 'body' => 'Nice']);
    actingAs(user('admin'));

    bulkDelete(['keys' => [...keysOf(...$posts), '999', 'nope']]);
    expect(toasted())->toBe([
        'status' => 'warning',
        'title' => 'Deleted 1, skipped 8.',
        'body' => "Post 1, Post 2, Post 3 and 2 more skipped: Unfeature it first. Post 6 failed: Still in use by other records, so it can't be deleted. 2 skipped.",
    ]);
    assertDatabaseCount('posts', 6);

    bulkDelete(['keys' => keysOf($posts[0])]);
    expect(toasted())->toMatchArray(['status' => 'danger', 'title' => 'Deleted 0, skipped 1.']);
});

it('deletes what the query of the list matches, but the records unticked since', function () {
    $posts = array_map(fn (string $title): Post => article(['title' => $title]), ['rust one', 'rust two', 'rust three', 'go']);
    actingAs(user('admin'));

    bulkDelete(['all' => true, 'except' => [...keysOf($posts[1]), 'nope']], '?search=rust&page=2');
    expect(toasted()['title'])->toBe('Deleted 2.')->and(Post::query()->pluck('title')->all())->toBe(['rust two', 'go']);
});

it('deletes nothing where the list leaves out a part of the query, and says so of a hidden filter too', function () {
    article(['title' => 'rust one', 'featured' => true]);
    $stale = ['status' => 'danger', 'title' => "The list's filters no longer match this page, so nothing ran. Check them, then select the records again."];
    actingAs(user('admin'));
    foreach (['filter[unknown]=1', 'filter[status][]=draft&filter[status][]=gone', 'filter[featured]=maybe', 'tab=gone'] as $query) {
        bulkDelete(['all' => true], "?search=rust&{$query}")->assertRedirect('/admin/posts?page=1');
        expect(toasted())->toBe($stale);
    }

    Session::flush();
    Gate::before(fn ($user, string $ability): ?bool => $ability === 'delete' ? true : null);
    actingAs(user('editor', 'editor@example.com'));
    foreach (['filter[paid]=0', 'filter[unknown]=1'] as $query) {
        bulkDelete(['all' => true], "?{$query}");
        expect(toasted())->toBe($stale);
    }
    assertDatabaseCount('posts', 1);
    bulkDelete(['all' => true], '?filter[]=');
    expect(toasted()['title'])->toBe('Deleted 1.');
});

it("deletes nothing out of the user's reach", function () {
    $freelancer = user('freelancer');
    $other = article(['title' => 'Unseen']);
    Gate::before(fn ($user, string $ability): ?bool => $ability === 'delete' ? true : null);
    actingAs($freelancer);

    bulkDelete(['keys' => keysOf($other)]);
    expect(toasted())->toBe(['status' => 'danger', 'title' => 'Deleted 0, skipped 1.', 'body' => '1 skipped.']);
    bulkDelete(['all' => true]);
    expect(toasted()['title'])->toBe('Deleted 0.');
    assertDatabaseCount('posts', 1);
});

it('refuses a selection that is too large, malformed or of a list that the user may not see', function () {
    article();
    actingAs(user('admin'));

    bulkDelete(['keys' => array_map(strval(...), range(1, 1001))])->assertRedirect('/admin/posts?page=1');
    expect(toasted())->toBe(['status' => 'danger', 'title' => 'Select at most 1000 records at once.']);
    foreach ([[], ['keys' => '1'], ['keys' => [['1']]], ['all' => false], ['all' => true, 'keys' => ['1']], ['keys' => ['1'], 'except' => ['2']], ['all' => true, 'versions' => ['1' => 1]]] as $selection) {
        postJson('/admin/posts/bulk-actions/delete', $selection)->assertStatus(400);
    }
    postJson('/admin/posts/bulk-actions/publish', ['keys' => ['1']])->assertNotFound();
    postJson('/admin/posts/bulk-actions/delete', ['all' => true], ['Precognition' => 'true'])->assertNoContent();

    Session::flush();
    actingAs(user('guest-writer', 'guest@example.com'));
    postJson('/admin/posts/bulk-actions/delete', ['all' => true])->assertForbidden();
    assertDatabaseCount('posts', 1);
});

it('counts the records left out that the user may not view, and names none of them', function () {
    [$one, $two] = [article(['title' => 'Sealed']), article(['title' => 'Open'])];
    Gate::before(fn ($user, string $ability, array $on): ?bool => match (true) {
        $ability === 'delete' && ($on[0] ?? null) instanceof Post, $ability === 'view' && ($on[0] ?? null) instanceof Post && $on[0]->title === 'Sealed' => false,
        default => null,
    });
    actingAs(user('admin'));

    bulkDelete(['keys' => keysOf($one)]);
    expect(toasted()['body'])->toBe('1 skipped.');
    bulkDelete(['keys' => keysOf($two)]);
    expect(toasted()['body'])->toBe('Open skipped.');
});
