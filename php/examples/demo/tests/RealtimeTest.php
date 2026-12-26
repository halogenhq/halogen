<?php

declare(strict_types=1);

use App\Admin\CommentResource;
use App\Admin\PostResource;
use App\Admin\Widgets\IssueReach;
use App\Enums\CommentStatus;
use App\Enums\IssueStatus;
use App\Enums\Role;
use App\Events\IssueReachedReaders;
use App\Jobs\SendIssueEmail;
use App\Models\Comment;
use App\Models\Issue;
use App\Models\Post;
use App\Models\Subscriber;
use Halogen\Events\NotificationBroadcast;
use Halogen\Events\RecordsChanged;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Notification;
use Inertia\Testing\AssertableInertia;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\postJson;

/** @return array<string, list<string>> The events that a prop of the page follows, by channel. */
function followed(string $path, string $prop): array
{
    config(['broadcasting.default' => 'reverb', 'broadcasting.connections.reverb' => ['driver' => 'reverb', 'key' => 'forge-key', 'secret' => 'forge-secret', 'app_id' => 'forge', 'options' => ['host' => 'ws.theforge.test', 'port' => 443]]]);
    preg_match('/<script data-page="app" type="application\/json">(.*?)<\/script>/s', (string) get($path)->assertOk()->getContent(), $found);
    /** @var list<array{channel: array{name: string}, events: list<string>}> $listeners */
    $listeners = data_get(json_decode($found[1] ?? '', true), ['liveProps', $prop, 'listeners'], []);

    return array_column(array_map(fn (array $listener): array => [$listener['channel']['name'], $listener['events']], $listeners), 1, 0);
}

it('keeps the moderators\' queue, its count and its badge live', function () {
    actAs(Role::Moderator);
    $comments = ['halogen.admin.forge.comments' => ['RecordsChanged'], 'comments.forge' => ['CommentPosted']];

    get('/admin/forge/comments?page=1')->assertInertia(fn (AssertableInertia $page) => $page->where('resource.table.pollingInterval', 30_000)->where('resource.table.pollingToggle', true)->etc());
    expect(followed('/admin/forge/comments?page=1', 'tabCounts'))->toBe($comments)
        ->and(followed('/admin/forge', 'widget:audience-overview'))->toBe($comments)
        ->and(followed('/admin/forge', 'navigationBadges'))->toBe(['halogen-navigation.admin.forge' => ['halogen.navigation-badges'], 'comments.forge' => ['CommentPosted']]);

    Event::fake([RecordsChanged::class]);
    $comment = Comment::query()->where('status', CommentStatus::Pending)->whereHas('post', fn ($post) => $post->whereBelongsTo(magazine()))->firstOrFail();
    postJson("/admin/forge/comments/{$comment->id}/actions/approve")->assertRedirect();
    TestCase::assertRecordBroadcast(CommentResource::class, $comment);
});

it('shows a writer whose panel is open in their language that their post is out', function () {
    actAs(Role::Editor);
    $post = Post::query()->whereBelongsTo(persona(Role::Contributor))->where('published', false)->firstOrFail();
    Event::fake([NotificationBroadcast::class, RecordsChanged::class]);
    postJson("/admin/forge/posts/{$post->id}/actions/publish?version={$post->lock_version}")->assertRedirect();

    TestCase::assertNotificationBroadcast(persona(Role::Contributor), trans('Published', locale: 'vi'));
    TestCase::assertRecordBroadcast(PostResource::class, $post);
});

it('tells the desk of a send at each whole percent, which the issue\'s page counts', function () {
    /** @var TestCase $this */
    Notification::fake();
    Event::fake([IssueReachedReaders::class]);
    actAs(Role::Editor);
    $issue = Issue::query()->whereBelongsTo(magazine())->where('status', IssueStatus::Draft)->firstOrFail();
    $panel = $this->panel(tenant: magazine());
    expect($panel->widgetData(IssueReach::class, "issues/{$issue->id}")['stats'])->toBe([])
        ->and(followed('/admin/forge/issues', 'records'))->toBe(['halogen.admin.forge.issues' => ['RecordsChanged'], 'issues.forge' => ['IssueReachedReaders']])
        ->and(followed("/admin/forge/issues/{$issue->id}", 'widget:issue-reach'))->toHaveKey('issues.forge');

    $issue->forceFill(['status' => IssueStatus::Sent, 'readers' => 300, 'reached' => 0, 'track_opens' => false])->save();
    foreach (Subscriber::query()->whereBelongsTo(magazine())->limit(7)->get() as $reader) {
        (new SendIssueEmail($issue->id, $reader->id))->handle();
    }

    // Seven of three hundred pass two whole percents.
    Event::assertDispatchedTimes(IssueReachedReaders::class, 2);
    Event::assertDispatched(IssueReachedReaders::class, fn (IssueReachedReaders $event): bool => $event->broadcastOn()->name === 'private-issues.forge' && $event->broadcastWith() === ['issue' => $issue->id]);
    expect($panel->widgetData(IssueReach::class, "issues/{$issue->id}"))->toHaveKey('stats.0.value', 7)->toHaveKey('stats.0.progress.maxValue', 300)->toHaveCount(1, 'stats');
});

it('shows who opened a sent issue that tracks its opens', function () {
    /** @var TestCase $this */
    actAs(Role::Editor);
    $sent = Issue::query()->whereBelongsTo(magazine())->where('status', IssueStatus::Sent)->orderBy('number');
    $panel = $this->panel(tenant: magazine());

    expect($panel->widgetData(IssueReach::class, 'issues/'.$sent->clone()->firstOrFail()->id)['stats'])->toHaveCount(2)
        ->and($panel->widgetData(IssueReach::class, 'issues/'.$sent->clone()->where('track_opens', false)->firstOrFail()->id)['stats'])->toHaveCount(1);
});
