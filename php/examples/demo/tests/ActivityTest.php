<?php

declare(strict_types=1);

use App\Admin\Actions\PurgeCache;
use App\Enums\IssueStatus;
use App\Enums\Role;
use App\Jobs\ReindexPost;
use App\Models\AgendaItem;
use App\Models\Issue;
use App\Models\Post;
use App\Models\Tag;
use App\Models\User;
use Halogen\ActivityLog\ActivityLogEntry;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Queue;
use Illuminate\Support\Str;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\artisan;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

/**
 * @param  array<string, mixed>  $query
 * @return array<string, mixed>
 */
function activityOf(string $title, array $query = []): array
{
    /** @var array<string, mixed> */
    return get("/admin/{$title}/activity?".http_build_query($query))->assertOk()->inertiaProps();
}

/** @return list<array<string, mixed>> */
function historyOf(string $path): array
{
    $page = get($path)->assertOk();
    $version = data_get($page->inertiaPage(), 'version');

    /** @var list<array<string, mixed>> */
    return get($path, [
        'X-Inertia' => 'true', 'X-Inertia-Version' => is_string($version) ? $version : '', 'X-Inertia-Partial-Component' => 'Halogen/Resources/View', 'X-Inertia-Partial-Data' => 'activity',
    ])->assertOk()->json('props.activity.data');
}

it('keeps a post\'s history, with its fee for those who read it', function () {
    actingAs(persona(Role::Admin));
    from('/admin/forge/posts/2/edit')->patch('/admin/forge/posts/2', ['title' => 'The compiler handbook', 'fee' => '1500000'])->assertSessionHasNoErrors();
    [$reindexed, $updated] = historyOf('/admin/forge/posts/2');
    expect($reindexed)->toMatchArray(['event' => 'reindexed', 'kind' => 'action', 'label' => 'Reindexed'])->and(data_get($reindexed, 'actor.id'))->toBe(1)
        ->and(data_get($updated, 'changes.*.field'))->toContain('title', 'fee');

    actingAs(persona(Role::Viewer));
    expect(data_get(historyOf('/admin/forge/posts/2')[1], 'changes.*.field'))->toBe(['title']);
    actingAs(persona(Role::Moderator));
    expect(historyOf('/admin/forge/posts/2')[0]['label'])->toBe('Đã lập chỉ mục lại');
    actingAs(persona(Role::Editor));
    get('/admin/forge/activity')->assertForbidden();
});

it('tells who saved their profile, and only its owner what changed', function (Role $role, bool $isOwn) {
    actingAs($member = persona($role));
    $sent = get('/admin/forge/profile')->assertOk()->inertiaProps('record');
    from('/admin/forge/profile')->patch('/admin/forge/profile', [...(array) $sent, 'bio' => 'Edits the magazine.'])->assertSessionHasNoErrors();
    actingAs(persona(Role::Admin));
    $query = ['filter' => ['resource' => ['profile'], 'event' => ['page_saved'], 'user_id' => [(string) $member->id]]];

    expect(data_get(activityOf('forge', $query), 'records.data.*.entry.changes.*.field'))->toBe($isOwn ? ['bio'] : [])
        ->and(data_get(activityOf('forge', $query), 'records.data'))->toHaveCount(1)
        ->and(data_get(activityOf('anvil', ['filter' => ['event' => ['page_saved']]]), 'records.data'))->toBe([]);
})->with([[Role::Editor, false], [Role::Admin, true]]);

it('opens a colleague\'s trail from their page', function () {
    actingAs(persona(Role::Admin));
    $page = get('/admin/forge/staff/2')->assertOk();
    expect($page->inertiaProps('actionStates.activity.url'))->toBe(url('/admin/forge/activity').'?filter%5Buser_id%5D%5B0%5D=2');
    actingAs(persona(Role::Editor));
    expect(get('/admin/forge/staff/2')->assertOk()->inertiaProps('actionStates'))->not->toHaveKey('activity');
});

it('logs the posts that a bulk run published as one', function () {
    actingAs(persona(Role::Editor));
    from('/admin/forge/posts')->post('/admin/forge/posts/bulk-actions/publish-selected', ['keys' => ['1', '2', '4', '12'], 'versions' => ['1' => '*', '2' => '*', '4' => '*', '12' => '*']]);
    $batches = ActivityLogEntry::query()->where('event', 'publish-selected')->orderBy('record_key')->pluck('batch', 'record_key');
    expect($batches->keys()->all())->toEqualCanonicalizing(['4', '12'])->and($batches->unique())->toHaveCount(1)
        ->and(historyOf('/admin/forge/posts/4')[0])->toMatchArray(['kind' => 'bulkAction', 'batchSize' => 2]);
});

it('keeps a deleted post in the history of its own title, for a year', function () {
    actingAs(persona(Role::Admin));
    from('/admin/forge/posts')->post('/admin/forge/posts/5/actions/delete');
    TestCase::assertActivityLogged('deleted', (new Post)->forceFill(['id' => 5]), persona(Role::Admin));
    $query = ['filter' => ['resource' => ['posts'], 'event' => ['deleted']], 'search' => '5'];
    expect(data_get(activityOf('forge', $query), 'records.data.0.entry.kind'))->toBe('deleted')->and(data_get(activityOf('forge', $query), 'records.data.0.entry.recordUrl'))->toBeNull()
        ->and(data_get(activityOf('anvil', $query), 'records.data'))->toBe([]);

    Date::setTestNow(now()->addDays(366));
    from('/admin/forge/tags')->patch('/admin/forge/tags/2', ['name' => 'Laravel framework', 'handle' => 'laravel'])->assertSessionHasNoErrors();
    artisan('halogen:prune');
    expect(ActivityLogEntry::query()->where('event', 'deleted')->exists())->toBeFalse();
    TestCase::assertActivityLogged('updated', Tag::query()->findOrFail(2));
});

it('reindexes a post once its save is through', function () {
    Queue::fake([ReindexPost::class]);
    actingAs(persona(Role::Editor));
    from('/admin/forge/posts/2/edit')->patchJson('/admin/forge/posts/2', ['title' => ''])->assertUnprocessable();
    Queue::assertNothingPushed();
    from('/admin/forge/posts/2/edit')->patch('/admin/forge/posts/2', ['title' => 'The compiler handbook'])->assertSessionHasNoErrors();
    Queue::assertPushed(fn (ReindexPost $job): bool => $job->post->id === 2 && $job->actor?->id === 2);
});

it("names a meetup's slots and a cluster's links by their whole path", function () {
    actingAs(persona(Role::Admin));
    $slot = AgendaItem::query()->firstOrFail();
    $agenda = "/admin/forge/meetups/{$slot->meetup_id}/agenda-items";
    from($agenda)->patch("{$agenda}/{$slot->id}", ['title' => 'Welcome', 'starts_at' => '18:30'])->assertSessionHasNoErrors();
    post('/admin/forge/website/redirects', ['from_path' => '/read/forge/old', 'to_path' => '/read/forge/new', 'status' => 'found'])->assertSessionHasNoErrors();

    foreach (['meetups/agenda-items' => 'updated', 'website/redirects' => 'created'] as $resource => $event) {
        expect(data_get(activityOf('forge', ['filter' => ['resource' => [$resource]]]), 'records.data.*.entry.event'))->toBe([$event]);
    }
});

it('gives readers fresh pages once an editor purges the cache', function () {
    actingAs(persona(Role::Viewer));
    from('/admin/forge/website/settings')->post('/admin/forge/website/settings/actions/purge-cache');
    expect(Cache::get(PurgeCache::GENERATION))->toBeNull();
    actingAs(persona(Role::Editor));
    from('/admin/forge/website/settings')->post('/admin/forge/website/settings/actions/purge-cache')->assertRedirect('/admin/forge/website/settings');
    expect(Cache::get(PurgeCache::GENERATION))->toEqual(1);
});

it('keeps who logged in and who was refused a page', function () {
    $editor = persona(Role::Editor);
    post('/admin/login', ['email' => $editor->email, 'password' => 'password'])->assertRedirect('/admin/multi-factor-authentication/challenge');
    TestCase::assertActivityNotLogged('logged_in', by: $editor);
    post('/admin/multi-factor-authentication/challenge', ['provider' => 'app', 'code' => TestCase::appAuthenticationCode($editor)])->assertRedirect();
    TestCase::assertActivityLogged('logged_in', by: $editor);
    get('/admin/forge/activity')->assertForbidden();
    TestCase::assertActivityLogged('authorization_denied', by: $editor);
});

it("logs that a colleague's API token changed, and never the token", function () {
    actingAs(persona(Role::Admin));
    $member = persona(Role::Author);
    $member->forceFill(['api_token' => $before = Str::random(40)])->save();
    from("/admin/forge/staff/{$member->id}/edit")->patch("/admin/forge/staff/{$member->id}", [...$member->only('name', 'email', 'bio', 'timezone'), 'categories' => [], 'api_token' => $after = Str::random(40)])->assertSessionHasNoErrors();
    $entry = ActivityLogEntry::query()->where('resource', 'staff')->where('record_key', (string) $member->id)->latest('id')->firstOrFail();

    expect($member->refresh()->api_token)->toBe($after)->and($member->getRawOriginal('api_token'))->not->toContain($after);
    foreach ([$entry->getAttributes(), historyOf("/admin/forge/staff/{$member->id}")] as $kept) {
        $json = json_encode($kept, JSON_THROW_ON_ERROR);
        expect($json)->toContain('api_token');
        expect($json)->not->toContain($before, $after);
    }
});

it("tells which language of an issue's preheader changed", function () {
    actingAs(persona(Role::Admin));
    $issue = Issue::query()->where('publication_id', 1)->where('status', IssueStatus::Draft)->firstOrFail();
    from("/admin/forge/issues/{$issue->id}/edit")->patch("/admin/forge/issues/{$issue->id}", formOf("/admin/forge/issues/{$issue->id}", ['preheader' => ['vi' => 'Tuần này ở The Forge']]))->assertSessionHasNoErrors();
    expect(data_get(historyOf("/admin/forge/issues/{$issue->id}")[0], 'changes.*.field'))->toBe(['preheader.vi']);
});

it('tells of a block whose text or place changed, whatever order the engine keeps its keys in', function () {
    actingAs(persona(Role::Admin));
    $issue = Issue::query()->where('publication_id', 1)->where('status', IssueStatus::Draft)->firstOrFail();
    $path = "/admin/forge/issues/{$issue->id}";
    $reversed = array_map(fn (array $block): array => array_reverse([...$block, 'data' => array_reverse($block['data'])]), $issue->sections);
    DB::table('issues')->where('id', $issue->id)->update(['sections' => json_encode($reversed, JSON_THROW_ON_ERROR)]);

    from("{$path}/edit")->patch($path, formOf($path, ['preheader' => ['vi' => 'Tuần này ở The Forge']]))->assertSessionHasNoErrors();
    expect(data_get(historyOf($path)[0], 'changes.*.field'))->toBe(['preheader.vi']);

    from("{$path}/edit")->patch($path, formOf($path, ['sections' => array_reverse($issue->sections)]))->assertSessionHasNoErrors();
    expect(data_get(historyOf($path)[0], 'changes.*.field'))->toBe(['sections']);
});

it('names a deleted colleague to nobody, whom the staff list keeps from some', function () {
    actingAs(persona(Role::Admin));
    [$one, $two] = array_map(fn (string $name): User => User::query()->forceCreate(['name' => $name, 'email' => Str::slug($name).'@example.com', 'password' => 'password', 'role' => Role::Editor, 'email_verified_at' => now()]), ['Grace Hopper', 'Alan Turing']);
    foreach ([$one, $two] as $reviewer) {
        $reviewer->publications()->attach(1);
        from('/admin/forge/posts/1/edit')->patch('/admin/forge/posts/1', formOf('/admin/forge/posts/1', ['reviewer_id' => $reviewer->id]))->assertSessionHasNoErrors();
    }
    $titles = fn (): array => array_column((array) data_get(collect(historyOf('/admin/forge/posts/1'))->firstWhere('event', 'updated'), 'changes.0.optionLabels.reviewer_id'), 'label');
    expect($titles())->toBe(["Grace Hopper ({$one->email})", "Alan Turing ({$two->email})"]);
    // A writer lists nobody else.
    actingAs(persona(Role::Author));
    expect($titles())->toBe([]);
    actingAs(persona(Role::Admin));

    $one->delete();
    expect($titles())->toBe(["Alan Turing ({$two->email})"]);
});
