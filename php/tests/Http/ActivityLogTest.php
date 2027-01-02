<?php

declare(strict_types=1);

use Halogen\Action\ActionChange;
use Halogen\ActivityLog\ActivityLog;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\ActivityLog\ActivityProblems;
use Halogen\Events\AccountDeleted;
use Halogen\Events\ActionRan;
use Halogen\Events\BulkActionRan;
use Halogen\Imports\CsvRows;
use Halogen\Panel;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Ledger\License;
use Halogen\Tests\Fixtures\Ledger\PostResource;
use Halogen\Tests\Fixtures\Ledger\StaffResource;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\LedgerTestCase;
use Halogen\Tests\MigratedTables;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Str;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\artisan;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patch;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(LedgerTestCase::class);

/** @return list<ActivityLogEntry> The oldest first. */
function logged(): array
{
    return array_values(ActivityLogEntry::query()->orderBy('id')->get()->all());
}

/**
 * @param  array<string, string>  $query
 * @return TestResponse<Response>
 */
function timeline(string $path, array $query = []): TestResponse
{
    return get("/ledger/{$path}?".http_build_query($query), [
        'X-Inertia' => 'true', 'X-Inertia-Version' => version('ledger'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/View', 'X-Inertia-Partial-Data' => 'activity',
    ])->assertOk();
}

/** @return list<array<string, mixed>> The entries of a record, the newest first. */
function entriesOf(string $path): array
{
    /** @var list<array<string, mixed>> */
    return timeline($path)->json('props.activity.data');
}

it('logs each write with what it changed, for those who read the record', function () {
    $ada = user('admin');
    $post = article(['fee' => 90]);
    actingAs($ada);
    patch("/ledger/posts/{$post->id}", ['title' => 'Rust at work', 'fee' => '120', 'status' => 'in_review'])->assertSessionHasNoErrors();
    patch("/ledger/posts/{$post->id}", ['title' => 'Rust at work'])->assertSessionHasNoErrors();

    $props = wire(propsOf(get("/ledger/posts/{$post->id}"), 'ResourcesViewProps'));
    expect($props)->toMatchArray(['hasActivity' => true, 'activityUrl' => "/ledger/activity?filter%5Bresource%5D%5B0%5D=posts&filter%5Brecord_key%5D={$post->id}"])
        ->and(array_key_exists('activity', $props))->toBeFalse();

    $entries = entriesOf("posts/{$post->id}");
    expect($entries)->toHaveCount(1)
        ->and($entries[0])->toMatchArray(['event' => 'updated', 'kind' => 'updated', 'label' => 'Updated', 'recordKey' => (string) $post->id, 'resource' => 'posts'])
        ->and(data_get($entries[0], 'actor.id'))->toBe($ada->id)
        ->and(data_get($entries[0], 'changes.*.field'))->toBe(['title', 'status', 'fee'])
        ->and(data_get($entries[0], 'changes.0'))->toMatchArray(['label' => 'Title', 'old' => 'Rust in production', 'new' => 'Rust at work', 'restorable' => true])
        ->and(data_get($entries[0], 'changes.1.old'))->toBe('draft')
        ->and(data_get($entries[0], 'changes.2.new'))->toBe('120.00')
        ->and(data_get($entries[0], 'changes.0.component.component'))->toBe('TextInput');

    // The fee is for its writer and admins.
    Session::invalidate();
    actingAs(user('editor', 'editor@example.com'));
    expect(data_get(entriesOf("posts/{$post->id}"), '0.changes.*.field'))->toBe(['title', 'status'])
        ->and(wire(propsOf(get("/ledger/posts/{$post->id}"), 'ResourcesViewProps')))->not->toHaveKey('activityUrl');

    // The policy's `viewActivity()` keeps the timeline from a freelancer who reads the post.
    Session::invalidate();
    actingAs(user('freelancer', 'freelancer@example.com'));
    expect(wire(propsOf(get("/ledger/posts/{$post->id}"), 'ResourcesViewProps')))->not->toHaveKeys(['hasActivity', 'activity']);
    getJson("/ledger/posts/{$post->id}/activity/".logged()[0]->id.'/restore')->assertForbidden();
});

it('logs the record that createRecord() saved, and none that it found', function () {
    $ada = user('admin');
    actingAs($ada);
    foreach ([1, 2] as $_) {
        post('/ledger/posts', ['title' => 'Rust at work', 'status' => 'draft'])->assertRedirect();
    }

    $post = Post::query()->sole();
    $entry = array_values(array_filter(logged(), fn (ActivityLogEntry $entry): bool => $entry->resource === 'posts'));
    expect($post->author_id)->toBe($ada->id)
        ->and($entry)->toHaveCount(1)
        ->and($entry[0]->event)->toBe('created')
        ->and($entry[0]->record_key)->toBe((string) $post->id)
        ->and($entry[0]->changed('title'))->toBeTrue()
        ->and($entry[0]->changed('fee'))->toBeFalse();
});

it('keeps no value of a secret', function () {
    $ada = user('admin');
    $grace = user('editor', 'grace@example.com', 'Grace Hopper');
    actingAs($ada);
    patch("/ledger/staff/{$grace->id}", ['name' => 'Grace B. Hopper', 'password' => 'another-password', 'remember_token' => 'a-token'])->assertSessionHasNoErrors();

    $kept = (string) json_encode(logged());
    expect(Str::contains($kept, ['another-password', 'a-token', '$2y$']))->toBeFalse();
    expect(data_get(entriesOf("staff/{$grace->id}"), '0.changes'))->toEqual([
        ['component' => data_get(entriesOf("staff/{$grace->id}"), '0.changes.0.component'), 'field' => 'name', 'label' => 'Name', 'old' => 'Grace Hopper', 'new' => 'Grace B. Hopper', 'restorable' => true],
        ['field' => 'password', 'label' => 'Password', 'old' => null, 'new' => null, 'masked' => true],
        ['field' => 'remember_token', 'label' => 'Remember token', 'old' => null, 'new' => null, 'masked' => true],
    ]);
});

it('logs a run by its action, with one batch for the records that it took', function () {
    $ada = user('admin');
    [$one, $two, $three] = [article(), article(['title' => 'Skipped']), article(['title' => 'Go in production'])];
    actingAs($ada);
    post("/ledger/posts/{$one->id}/actions/publish", ['title' => 'Rust, live', 'published_at' => null])->assertSessionHasNoErrors();
    post('/ledger/posts/bulk-actions/publish-selected', ['keys' => [(string) $two->id, (string) $three->id]]);
    post('/ledger/posts/bulk-actions/delete', ['keys' => [(string) $one->id, (string) $three->id]]);

    $log = logged();
    expect(array_map(fn (ActivityLogEntry $entry): array => [$entry->event, $entry->record_key], $log))->toBe([
        ['publish', (string) $one->id], ['publish-selected', (string) $three->id], ['delete', (string) $one->id], ['delete', (string) $three->id],
    ])->and($log[0]->batch)->toBeNull()->and($log[2]->batch)->toBe($log[3]->batch)->toBeString()
        ->and($log[0]->changes[0])->toEqual(['field' => 'title', 'old' => 'Rust in production', 'new' => 'Rust, live'])
        // A deleted record's entry keeps what it held.
        ->and($log[2]->changes[0])->toEqual(['field' => 'title', 'old' => 'Rust, live', 'new' => null]);

    $rows = activity(['filter' => ['event' => ['delete', 'publish']]]);
    expect(data_get($rows, 'records.data.*.label'))->toBe(['Deleted with 1 other record', 'Deleted with 1 other record', 'Ran Publish'])
        ->and(data_get($rows, 'records.data.0.entry'))->toMatchArray(['kind' => 'bulkAction', 'batchSize' => 2])
        ->and(data_get($rows, 'records.data.2.entry.kind'))->toBe('action');
});

it('logs what an action reported beyond the record\'s columns, under its label', function () {
    $ran = [];
    Event::listen(function (ActionRan|BulkActionRan $event) use (&$ran): void {
        $ran[] = array_map(fn (ActionChange $change): array => [$change->name, $change->old, $change->new], $event->actionChanges);
    });
    [$one, $two, $three] = [article(), article(['title' => 'Failing']), article(['title' => 'Go in production'])];
    actingAs(user('admin'));
    post("/ledger/posts/{$one->id}/actions/license")->assertSessionHasNoErrors();
    post('/ledger/posts/bulk-actions/license-selected', ['keys' => [(string) $one->id, (string) $two->id, (string) $three->id]]);

    expect($ran)->toBe([[['title', null, 'Thanh Ha'], ['licence_key', null, null]], [['rights_holder', null, 'Licensed']], [['rights_holder', null, 'Go in production']]])
        ->and(Str::contains((string) json_encode(logged()), ['old-key', 'new-key']))->toBeFalse();

    $entries = entriesOf("posts/{$one->id}");
    expect($entries)->toHaveCount(2)
        ->and($entries[0]['changes'])->toEqual([['field' => 'rights_holder', 'label' => 'Rights holder', 'old' => null, 'new' => 'Licensed']])
        ->and(data_get($entries[1], 'changes.0'))->toMatchArray(['label' => 'Title', 'new' => 'Licensed', 'restorable' => true])
        ->and(array_slice((array) $entries[1]['changes'], 1))->toEqual([
            ['field' => 'title', 'label' => 'Rights holder', 'old' => null, 'new' => 'Thanh Ha'],
            ['field' => 'licence_key', 'label' => 'Licence key', 'old' => null, 'new' => null, 'masked' => true],
        ]);

    $restore = "/ledger/posts/{$one->id}/activity/".logged()[0]->id.'/restore';
    postJson($restore, ['fields' => ['licence_key']])->assertUnprocessable();
    expect(data_get(getJson($restore)->json(), 'changes.*.new'))->toBe(['Rust in production']);
    expect(fn () => (new License)->handle($one))->toThrow(LogicException::class, 'nothing runs on one record here');
});

it('leaves no entry of a write that fails, or of what isn\'t logged', function () {
    $post = article();
    actingAs(user('admin'));
    patch("/ledger/notes/{$post->id}", ['title' => 'A note'])->assertSessionHasNoErrors();
    patchJson("/ledger/posts/{$post->id}", ['title' => ''])->assertUnprocessable();
    patch('/ledger/settings', ['name' => 'Broken'])->assertServerError();
    expect(logged())->toBe([]);

    LedgerTestCase::assertActivityNotLogged('updated', panel: 'ledger');
});

it('logs a page\'s save, a refusal and a job\'s own event', function () {
    $ada = user('admin');
    $post = article();
    actingAs($ada);
    patch('/ledger/settings', ['name' => 'The Daily', 'token' => 'sk-90417355'])->assertSessionHasNoErrors();
    app(ActivityLog::class)->record('reindexed', PostResource::class, $post, $ada->id, panel: 'ledger');
    LedgerTestCase::assertActivityLogged('page_saved', by: $ada, panel: 'ledger');
    LedgerTestCase::assertActivityLogged('reindexed', $post, $ada, 'ledger');
    LedgerTestCase::assertActivityNotLogged('reindexed', article(), panel: 'ledger');

    Session::invalidate();
    actingAs(user('proofreader', 'proof@example.com'));
    get("/ledger/posts/{$post->id}/edit")->assertForbidden();
    Session::invalidate();
    actingAs($ada);

    [$denied, $run, $saved] = array_column((array) data_get(activity(), 'records.data'), 'entry');
    expect($denied)->toMatchArray(['kind' => 'security', 'event' => 'authorization_denied', 'label' => 'Tried to open a page without access'])
        ->and(data_get($denied, 'changes.*.new'))->toBe(['GET', "/ledger/posts/{$post->id}/edit"])
        ->and($run)->toMatchArray(['kind' => 'action', 'event' => 'reindexed', 'label' => 'Reindexed', 'recordUrl' => "/ledger/posts/{$post->id}"])
        ->and($saved)->toMatchArray(['kind' => 'updated', 'event' => 'page_saved', 'label' => 'Saved', 'resource' => 'settings'])
        ->and(data_get($saved, 'changes.*.new'))->toBe(['The Daily', null])
        ->and(data_get($saved, 'changes.1.masked'))->toBeTrue()
        ->and((string) json_encode(logged()))->not->toContain('sk-90417355');
});

it('pages the timeline and the Activity page without a gap', function () {
    $post = article();
    $ada = user('admin');
    for ($at = 0; $at < 130; $at++) {
        app(ActivityLog::class)->record("run-{$at}", PostResource::class, $post, $ada->id, panel: 'ledger');
    }
    actingAs($ada);
    $first = timeline("posts/{$post->id}");
    $next = $first->json('scrollProps.activity.nextPage');
    assert(is_string($next));
    expect($first->json('props.activity.data.*.event'))->toHaveCount(20)
        ->and($first->json('props.activity.data.0.event'))->toBe('run-129')
        ->and(timeline("posts/{$post->id}", ['activity' => $next])->json('props.activity.data.0.event'))->toBe('run-109')
        ->and(timeline("posts/{$post->id}", ['activity' => base64_encode('{"id":"1 or 1","_pointsToNextItems":true}')])->json('props.activity.data.0.event'))->toBe('run-129');

    expect(data_get(activity(), 'resource.navigationLabel'))->toBe('Activity')
        ->and(data_get(activity(['page' => 5]), 'records.data.0.event'))->toBe('run-29')
        ->and(data_get(activity(['page' => 5]), 'records.next_page_url'))->toContain('page=6')
        ->and(data_get(activity(['page' => 6]), 'records.next_page_url'))->toBeNull()
        ->and(data_get(activity(['page' => 9]), 'records.data'))->toBe([])
        ->and(data_get(activity(['search' => (string) $post->id, 'per_page' => 50]), 'records.data'))->toHaveCount(50)
        ->and(data_get(activity(['search' => '999']), 'records.data'))->toBe([]);
});

it('names the record on the Activity page, for who sees its title', function () {
    [$post, $grace] = [article(['fee' => 90]), user('editor', 'grace@example.com', 'Grace Hopper')];
    actingAs(user('admin'));
    patch("/ledger/posts/{$post->id}", ['title' => 'Rust at work', 'fee' => '90', 'status' => 'draft'])->assertSessionHasNoErrors();
    patch("/ledger/staff/{$grace->id}", ['name' => 'Grace B. Hopper'])->assertSessionHasNoErrors();
    app(ActivityLog::class)->record('reindexed', PostResource::class, $post->refresh(), panel: 'ledger');
    $titled = (string) $post->fee;
    expect(array_map(fn (ActivityLogEntry $entry): ?string => $entry->record_title, logged()))->toBe(["Rust at work ({$titled})", 'Grace B. Hopper', "Rust at work ({$titled})"])
        ->and(data_get(activity(), 'records.data.*.record'))->toBe(["Rust at work ({$titled})", 'Grace B. Hopper', "Rust at work ({$titled})"])
        ->and(data_get(activity(), 'records.data.0.record_kind'))->toBe('Post')
        ->and(data_get(activity(['search' => 'AT WORK']), 'records.data'))->toHaveCount(2);

    // A reader who doesn't see the fee gets no title that may hold it, and no match of one.
    Session::invalidate();
    Gate::define('see-stock', fn (User $user): bool => true);
    actingAs(user('viewer', 'board@example.com'));
    expect(data_get(activity(), 'records.data.*.record'))->toBe([(string) $post->id, (string) $post->id])
        ->and(data_get(activity(['search' => 'at work']), 'records.data'))->toBe([])
        ->and(data_get(activity(['search' => (string) $post->id, 'filter' => ['resource' => ['posts']]]), 'records.data'))->toHaveCount(2);
});

it('keeps no title that the model hides', function () {
    $ada = user('admin');
    app(ActivityLog::class)->record('reviewed', StaffResource::class, $ada, panel: 'ledger');
    app(ActivityLog::class)->record('reviewed', StaffResource::class, $ada->makeHidden('name'), panel: 'ledger');

    expect(array_map(fn (ActivityLogEntry $entry): ?string => $entry->record_title, logged()))->toBe([$ada->name, null]);
});

it('names nobody in the entry of an account that is gone', function () {
    Event::dispatch(new AccountDeleted('ledger', 7, '203.0.113.7'));

    expect(logged()[0]->event)->toBe('account_deleted')->and(logged()[0]->user_id)->toBeNull()
        ->and(array_column(logged()[0]->changes, 'new', 'field'))->toBe(['account' => '7', 'ip' => '203.0.113.7']);
});

it('lists the logins once the filter asks for them', function () {
    actingAs($ada = user('admin'));
    foreach (['logged_in', 'logged_out', 'password_changed'] as $event) {
        ActivityLogEntry::query()->forceCreate(['user_id' => (string) $ada->id, 'panel' => 'ledger', 'event' => $event, 'changes' => []]);
    }
    expect(data_get(activity(), 'records.data.*.event'))->toBe(['password_changed'])
        ->and(data_get(activity(['filter' => ['logins' => '1']]), 'records.data.*.event'))->toBe(['logged_out', 'logged_in'])
        ->and(data_get(activity(['filter' => ['user_id' => [(string) $ada->id]]]), 'records.data'))->toHaveCount(3);
});

it('opens the Activity page for its ability alone, on the records that the user may view', function () {
    [$post, $grace] = [article(), user('editor', 'grace@example.com', 'Grace Hopper')];
    actingAs($grace);
    get('/ledger/activity')->assertForbidden();
    patch("/ledger/posts/{$post->id}", ['title' => 'Rust at work']);

    Session::invalidate();
    actingAs($ada = user('admin'));
    $props = activity();
    expect(data_get($props, 'resource.slug'))->toBe('activity')
        ->and(data_get($props, 'resource.table.filters.*.name'))->toBe(['user_id', 'resource', 'event', 'logins', 'created_at'])
        ->and(data_get($props, 'resource.table.filters.0.options'))->toBe([$grace->id => 'Grace Hopper'])
        ->and(array_keys((array) data_get($props, 'resource.table.filters.1.options')))->toBe(['posts', 'staff', 'settings', 'activity'])
        ->and(data_get(activity(['filter' => ['user_id' => [(string) $grace->id], 'resource' => ['posts']]]), 'records.data.0.actor'))->toBe('Grace Hopper')
        ->and(data_get(activity(['filter' => ['resource' => ['staff']]]), 'records.data'))->toBe([])
        // A resource that the page doesn't offer is no filter.
        ->and(data_get(activity(['filter' => ['resource' => ['notes']]]), 'records.data'))->toHaveCount(2);

    DB::table('posts')->delete();
    expect(data_get(activity(['filter' => ['event' => ['updated']]]), 'recordUrls'))->toEqual([logged()[1]->id => null]);
});

it('restores what the user may still write, over the version that they saw', function () {
    $post = article(['fee' => 90]);
    actingAs(user('admin'));
    patch("/ledger/posts/{$post->id}", ['title' => 'Rubbish', 'fee' => '1']);
    patch("/ledger/posts/{$post->id}", ['title' => 'Rubbish', 'status' => 'in_review']);
    $url = data_get(entriesOf("posts/{$post->id}"), '1.restoreUrl');
    assert(is_string($url));

    $preview = getJson($url)->assertOk()->assertHeader('Cache-Control', 'no-store, private');
    expect($preview->json('changes.*.old'))->toBe(['Rubbish', '1.00'])->and($preview->json('changes.*.new'))->toBe(['Rust in production', '90.00'])
        ->and(getJson("{$url}?field=fee")->json('changes.*.field'))->toBe(['fee'])
        ->and($post->refresh()->title)->toBe('Rubbish');

    from("/ledger/posts/{$post->id}")->post($url, ['fields' => ['title']], ['If-Match' => etag($post, 'stale')])->assertRedirect("/ledger/posts/{$post->id}");
    expect($post->refresh()->title)->toBe('Rubbish');
    from("/ledger/posts/{$post->id}")->post($url, ['fields' => ['title']], ['If-Match' => $preview->json('version')])->assertRedirect("/ledger/posts/{$post->id}");
    expect($post->refresh()->only('title', 'fee'))->toBe(['title' => 'Rust in production', 'fee' => '1.00']);

    [$restored, , $source] = entriesOf("posts/{$post->id}");
    expect($restored)->toMatchArray(['event' => 'values_restored', 'kind' => 'updated', 'restoredFrom' => ['createdAt' => $source['createdAt'], 'id' => $source['id']]]);
    $count = count(logged());
    post($url, ['fields' => ['title']])->assertRedirect();
    expect(logged())->toHaveCount($count);
});

it('refuses a restore of what the log kept no value of, and of another\'s entry', function () {
    [$post, $other] = [article(), article()];
    actingAs(user('admin'));
    patch("/ledger/posts/{$post->id}", ['title' => 'Rubbish']);
    $entry = logged()[0]->id;
    postJson("/ledger/posts/{$post->id}/activity/{$entry}/restore", ['fields' => ['fee', 'author_id']])->assertUnprocessable()->assertJson(['errors' => [
        'fee' => ['This entry kept no earlier value of Fee'], 'author_id' => ['This entry kept no earlier value of author_id'],
    ]]);
    postJson("/ledger/posts/{$post->id}/activity/{$entry}/restore", ['fields' => []])->assertUnprocessable()->assertJsonValidationErrorFor('fields');
    postJson("/ledger/posts/{$other->id}/activity/{$entry}/restore", ['fields' => ['title']])->assertNotFound();
    getJson("/ledger/posts/{$post->id}/activity/".strtolower((string) Str::ulid()).'/restore')->assertNotFound();
    getJson("/ledger/notes/{$post->id}/activity/{$entry}/restore")->assertNotFound();

    $post->forceFill(['title' => 'Printed'])->save();
    getJson("/ledger/posts/{$post->id}/activity/{$entry}/restore")->assertConflict();
    expect(entriesOf("posts/{$post->id}")[0])->not->toHaveKey('restoreUrl');

    Session::invalidate();
    actingAs(user('proofreader', 'proof@example.com'));
    postJson("/ledger/posts/{$post->id}/activity/{$entry}/restore", ['fields' => ['title']])->assertForbidden();
});

/**
 * @param  array<string, mixed>  $asked
 * @return list<list<string|null>> The rows of the file that the Activity page exports, its headers first.
 */
function exportedActivity(array $asked): array
{
    $file = (string) post('/ledger/activity/exports', $asked, ['X-Inertia' => 'true'])->assertStatus(409)->headers->get('X-Inertia-Location');
    $answer = get($file)->assertOk()->assertDownload('activity.csv');

    return iterator_to_array(CsvRows::of($answer->streamedContent(), 0, PHP_INT_MAX), false);
}

it('exports the entries that the page shows to those whom the panel lets', function () {
    Gate::define('see-stock', fn (User $user): bool => true);
    $ada = user('admin', name: 'Ada');
    $post = article(['fee' => 90]);
    actingAs($ada);
    patch("/ledger/posts/{$post->id}", ['title' => '=1+1', 'fee' => '120', 'status' => 'in_review', 'published_at' => null])->assertSessionHasNoErrors();
    patch("/ledger/staff/{$ada->id}", ['name' => 'Ada Lovelace', 'password' => 'another-password'])->assertSessionHasNoErrors();
    $time = logged()[0]->created_at->format('Y-m-d\TH:i:sp');

    expect(data_get(activity(), 'resource.table.exporter.columns.*.name'))->toBe(['time', 'actor', 'event', 'resource', 'record', 'record_key', 'field', 'before', 'after']);
    $of = ['User', 'Event', 'Resource', 'Record', 'Record ID', 'Field', 'Before', 'After'];
    expect(exportedActivity(['query' => 'filter%5Bresource%5D%5B%5D=posts']))->toBe([
        ['Time', ...$of],
        [$time, 'Ada Lovelace', 'Updated', 'Posts', '=1+1 (120.00)', (string) $post->id, 'Title', 'Rust in production', '=1+1'],
        [$time, 'Ada Lovelace', 'Updated', 'Posts', '=1+1 (120.00)', (string) $post->id, 'Status', 'Draft', 'In review'],
        [$time, 'Ada Lovelace', 'Updated', 'Posts', '=1+1 (120.00)', (string) $post->id, 'Fee', '90.00', '120.00'],
    ]);
    expect(array_slice(exportedActivity(['query' => 'filter%5Bresource%5D%5B%5D=staff', 'columns' => ['field', 'before', 'after']]), 1))->toBe([
        ['Name', 'Ada', 'Ada Lovelace'], ['Password', '', 'changed'],
    ]);
    // Without the columns of a change, an entry has one row.
    expect(exportedActivity(['query' => 'filter%5Bresource%5D%5B%5D=posts', 'columns' => ['event']]))->toBe([['Event'], ['Updated']]);

    $downloads = activity(['filter' => ['resource' => ['activity']]]);
    expect(data_get($downloads, 'records.data.*.event'))->toBe(array_fill(0, 3, 'export_downloaded'))
        ->and(data_get($downloads, 'records.data.0.entry.changes.0.new'))->toBe('activity.csv');

    // The owner doesn't see the fee, which the title tells of too.
    Session::invalidate();
    actingAs(user('owner', 'owner@example.com'));
    expect(array_slice(exportedActivity(['query' => 'filter%5Bresource%5D%5B%5D=posts', 'columns' => ['record', 'field']]), 1))->toBe([[(string) $post->id, 'Title'], [(string) $post->id, 'Status']]);
});

it('exports every page of the log', function () {
    $post = article();
    foreach (range(1, 130) as $_) {
        app(ActivityLog::class)->record('counted', PostResource::class, $post, panel: 'ledger');
    }
    actingAs(user('admin'));
    expect(data_get(activity(), 'records.data'))->toHaveCount(25)
        ->and(exportedActivity(['query' => 'filter%5Bresource%5D%5B%5D=posts&page=2&per_page=50', 'columns' => ['event']]))->toHaveCount(131);
});

it('keeps the export of the log from whom the panel does', function () {
    $file = function (): string {
        actingAs(user('admin'));

        return (string) post('/ledger/activity/exports', [], ['X-Inertia' => 'true'])->headers->get('X-Inertia-Location');
    };
    $link = $file();
    get(str_replace('signature=', 'signature=0', $link))->assertForbidden();
    Session::invalidate();
    Gate::define('see-stock', fn (User $user): bool => true);
    actingAs(user('editor', 'editor@example.com'));
    expect(data_get(activity(), 'resource.table'))->not->toHaveKey('exporter');
    postJson('/ledger/activity/exports')->assertForbidden();
    get($link)->assertForbidden();

    // The page's own ability comes first.
    Session::invalidate();
    Gate::define('see-stock', fn (User $user): bool => false);
    actingAs(user('owner', 'owner@example.com'));
    postJson('/ledger/activity/exports')->assertForbidden();
});

it('prunes the entries past the panel\'s retention', function () {
    $post = article();
    app(ActivityLog::class)->record('old', PostResource::class, $post, panel: 'ledger');
    Date::setTestNow(now()->addDays(31));
    app(ActivityLog::class)->record('recent', PostResource::class, $post, panel: 'ledger');
    artisan('halogen:prune');
    expect(array_column(logged(), 'event'))->toBe(['recent']);
});

it('names what keeps the log from working', function () {
    LedgerTestCase::assertPanelBoots('ledger');
    $panel = Panel::make('bare')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([PostResource::class]);
    $problems = app(ActivityProblems::class);
    /** @var array<class-string, Halogen\Resource<Model>> $restorable */
    $restorable = [PostResource::class => new PostResource];
    expect($problems->declared($panel->definition(), $restorable))->toHaveCount(1)
        ->and($problems->declared($panel->activityLog()->activityLogPageFor('nobody')->definition(), []))->toBe(['activityLogPageFor(): no gate has the ability [nobody].'])
        ->and(fn () => Panel::make('bare')->renderer(PlainRenderer::class)->accessFor('open-admin')->activityLogPageFor('see-stock')->definition())->toThrow(LogicException::class)
        ->and($problems->declared($panel->activityLogPageFor('see-stock')->activityLogExportFor('nobody')->definition(), []))->toBe(['activityLogExportFor(): no gate has the ability [nobody].'])
        ->and(fn () => Panel::make('bare')->renderer(PlainRenderer::class)->accessFor('open-admin')->activityLog()->activityLogExportFor('see-stock')->definition())->toThrow(LogicException::class, 'call activityLogPageFor()');
    Schema::dropColumns('halogen_activity_log', 'record_title');
    expect($problems->migrated($panel->definition())[0])->toContain('has no column [record_title]');
    Schema::drop('halogen_activity_log');
    MigratedTables::$paths = [];
    expect($problems->migrated($panel->definition())[0])->toContain('run `php artisan halogen:install bare --activity-log`');
});
