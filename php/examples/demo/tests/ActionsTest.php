<?php

declare(strict_types=1);

use App\Admin\Actions\ApproveSelected;
use App\Admin\Actions\ClearMyDrafts;
use App\Admin\Actions\MarkAsSpam;
use App\Admin\Actions\Publish;
use App\Admin\Actions\PublishSelected;
use App\Admin\Actions\RemindPendingReaders;
use App\Admin\Pages\SettingsPage;
use App\Admin\Plural;
use App\Admin\PostResource;
use App\Admin\RelationManagers\PostTags;
use App\Enums\CommentStatus;
use App\Enums\Role;
use App\Enums\Stage;
use App\Models\Comment;
use App\Models\Meetup;
use App\Models\Post;
use App\Models\Tag;
use App\Notifications\TestEmail;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Notification as NotificationFacade;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\postJson;

it('schedules a post from the modal of Publish, with the date that it holds', function () {
    actAs(Role::Editor);
    $post = Post::query()->where('stage', Stage::Ready)->where('published', false)->firstOrFail();
    $version = $post->lock_version;

    getJson("/admin/forge/posts/{$post->id}/action-modal?action=publish.schedule-post&input=".rawurlencode('{"published_at":"2031-02-01T02:00:00Z"}'))
        ->assertOk()->assertJsonPath('fill.publish_on', '2031-02-01T02:00:00Z');
    postJson("/admin/forge/posts/{$post->id}/actions/publish.schedule-post", ['publish_on' => '2031-02-01T02:00:00Z'])->assertRedirect();

    $post->refresh();
    expect($post->published)->toBeFalse()->and($post->published_at?->toJSON())->toBe('2031-02-01T02:00:00.000000Z')->and($post->lock_version)->toBe($version + 1);
});

it("keeps the desk's actions from a writer", function () {
    $writer = actAs(Role::Author);
    $draft = Post::query()->whereBelongsTo($writer)->where('published', false)->firstOrFail();
    $draft->forceFill(['stage' => Stage::Draft])->save();

    postJson("/admin/forge/posts/{$draft->id}/actions/change-author", ['user_id' => 1])->assertForbidden();
    postJson('/admin/forge/posts/actions/sync-partner-feed')->assertForbidden();
    postJson("/admin/forge/posts/{$draft->id}/actions/submit-for-review")->assertRedirect();
    expect($draft->refresh()->stage)->toBe(Stage::InReview);
    postJson("/admin/forge/posts/{$draft->id}/actions/submit-for-review")->assertForbidden();
});

it("files the partners' articles once, by their address", function () {
    $editor = actAs(Role::Editor);
    $feed = fn (string $title): array => [['title' => $title, 'url' => 'https://partner.example/a']];
    Http::fakeSequence('partners.theforge.example/*')->push($feed('First'))->push($feed('Second'))->pushStatus(503);

    postJson('/admin/forge/posts/actions/sync-partner-feed')->assertRedirect();
    postJson('/admin/forge/posts/actions/sync-partner-feed')->assertRedirect();
    postJson('/admin/forge/posts/actions/sync-partner-feed')->assertRedirect();

    $filed = Post::query()->where('canonical_url', 'https://partner.example/a')->get();
    expect($filed)->toHaveCount(1)->and($filed[0]->title)->toBe('Second')->and($filed[0]->user_id)->toBe($editor->id);
});

it('moderates a selection of comments', function () {
    actAs(Role::Moderator);
    $pending = Comment::query()->where('status', CommentStatus::Pending)->limit(2)->get();

    postJson('/admin/forge/comments/bulk-actions/approve-selected', ['keys' => $pending->map(fn (Comment $comment): string => (string) $comment->id)->all()])->assertRedirect();
    expect($pending->fresh()->pluck('status')->unique()->all())->toBe([CommentStatus::Approved]);
    get('/admin/forge/comments?tab=pending')->assertOk();
});

it("copies a post's section to the selected posts", function () {
    actAs(Role::Editor);
    [$source, $other] = Post::query()->whereNotNull('category_id')->get()->unique('category_id')->take(2)->values()->all();

    postJson("/admin/forge/posts/{$source->id}/actions/copy-category-to-selected", ['posts' => [(string) $other->id, '999999']])->assertRedirect();
    expect($other->refresh()->only(['category_id', 'subcategory_id']))->toBe($source->only(['category_id', 'subcategory_id']));
});

it("duplicates a meetup as next month's", function () {
    actAs(Role::Moderator);
    $meetup = Meetup::query()->firstOrFail();
    $meetup->forceFill(['starts_at' => Date::parse('2027-01-31 11:00:00'), 'ends_at' => Date::parse('2027-01-31 13:00:00'), 'registration_closes_at' => null])->save();

    postJson("/admin/forge/meetups/{$meetup->id}/actions/replicate")->assertRedirect()->assertSessionHasNoErrors();
    $copy = Meetup::query()->latest('id')->firstOrFail();
    expect($copy->id)->not->toBe($meetup->id)->and($copy->starts_at->toJSON())->toBe('2027-02-28T11:00:00.000000Z')->and($copy->title)->toBe($meetup->title);
});

it('dates and publishes a post from the header of its section, for the save to write', function () {
    $run = fn (Post $post) => postJson('/admin/forge/posts/form-actions/publish-now', ['action' => 'update', 'key' => $post->id, 'state' => ['published' => false]]);
    $draft = Post::query()->where('published', false)->firstOrFail();
    actAs(Role::Editor);
    Date::setTestNow('2031-01-01T00:00:00Z');

    $run($draft)->assertOk()->assertExactJson(['state' => ['published' => true, 'published_at' => '2031-01-01T00:00:00Z']]);
    expect($draft->refresh()->published)->toBeFalse();

    $contributor = actAs(Role::Contributor);
    $run(Post::query()->whereBelongsTo($contributor)->firstOrFail())->assertForbidden()->assertJsonPath('message', 'An editor publishes your posts');
});

it("asks a meetup's stream whether it answers", function () {
    actAs(Role::Moderator);
    $run = fn (array $state) => postJson('/admin/forge/meetups/form-actions/test-stream', ['action' => 'create', 'state' => $state]);
    Http::fakeSequence('live.theforge.example/*')->pushStatus(200)->pushStatus(503);

    foreach (['success', 'warning'] as $status) {
        $run(['online' => true, 'stream_url' => 'https://live.theforge.example/rust'])->assertOk()->assertJsonPath('notification.status', $status);
    }
    $run(['online' => true])->assertUnprocessable()->assertJsonPath('message', "Enter the stream's https:// address first");
    Http::assertSentCount(2);
});

it('mails the editor from the contact address that the form holds, five times an hour', function () {
    NotificationFacade::fake();
    $editor = actAs(Role::Editor);
    $run = fn (string $address) => postJson('/admin/forge/website/settings/form-actions/send-test-email', ['action' => 'update', 'state' => ['site_name' => 'The Forge', 'contact_email' => $address]]);

    $run('nobody')->assertUnprocessable()->assertJsonValidationErrors('contact_email');
    foreach (range(1, 4) as $ignored) {
        $run('desk@example.com')->assertOk()->assertJsonPath('notification.status', 'success');
    }
    NotificationFacade::assertSentTo($editor, TestEmail::class, fn (TestEmail $email): bool => $email->toMail($editor)->from === ['desk@example.com', null]);
    $run('desk@example.com')->assertTooManyRequests();
    NotificationFacade::assertSentTimes(TestEmail::class, 4);
});

it("clears a writer's drafts of the title, and nobody else's", function () {
    $writer = actAs(Role::Author);
    $published = $writer->posts()->where('published', true)->count();
    $others = Post::query()->whereNot('user_id', $writer->id)->count();

    postJson('/admin/forge/user-menu/actions/clear-my-drafts')->assertRedirect();
    expect($writer->posts()->where('published', false)->count())->toBe(0)
        ->and($writer->posts()->count())->toBe($published)
        ->and(Post::query()->whereNot('user_id', $writer->id)->count())->toBe($others);

    actAs(Role::Editor);
    postJson('/admin/forge/user-menu/actions/clear-my-drafts')->assertForbidden();
});

it('counts in the language of the reader', function () {
    expect(Plural::of(1, 'Deleted :count draft', 'Deleted :count drafts'))->toBe('Deleted 1 draft');
    app()->setLocale('vi');
    expect(Plural::of(3, 'Deleted :count draft', 'Deleted :count drafts'))->toBe('Đã xóa 3 bản nháp');
});

it('pins a venue where OpenStreetMap finds its address', function () {
    actAs(Role::Moderator);
    $run = fn (array $state) => postJson('/admin/forge/venues/form-actions/locate-on-map', ['action' => 'create', 'state' => $state]);
    Http::fakeSequence('nominatim.openstreetmap.org/*')->push([['lat' => '21.0245', 'lon' => '105.8532']])->push([])->pushStatus(500);
    $address = ['address' => '12 Hang Bai', 'city' => 'Hanoi', 'country_code' => 'VN'];

    $run($address)->assertOk()->assertJsonPath('state.latitude', 21.0245)->assertJsonPath('state.longitude', 105.8532);
    $run($address)->assertOk()->assertJsonPath('notification.status', 'warning');
    $run($address)->assertServiceUnavailable();
    $run(['city' => 'Hanoi'])->assertUnprocessable();
    Http::assertSent(fn (Request $request): bool => $request['countrycodes'] === 'vn' && $request->hasHeader('User-Agent', config()->string('app.name').' ('.config()->string('app.url').')'));
});

it('tells a test that names an action which its page doesn\'t place where to add it', function () {
    /** @var TestCase $this */
    actAs(Role::Admin);
    $desk = forge($this);
    $posts = $desk->resource(PostResource::class);
    $post = Post::query()->firstOrFail();
    $tags = $posts->relationManager(PostTags::class, $post);
    $says = fn (string $class, string $action, string $place): LogicException => new LogicException("{$class} places no action {$action} {$place}.");

    expect(fn () => $posts->callAction(MarkAsSpam::class, $post))->toThrow($says(PostResource::class, MarkAsSpam::class, 'on a record: add it to recordActions(), viewHeaderActions() or editHeaderActions()'))
        ->and(fn () => $posts->callAction(PublishSelected::class, $post))->toThrow($says(PostResource::class, PublishSelected::class, 'on a record: add it to recordActions(), viewHeaderActions() or editHeaderActions()'))
        ->and(fn () => $posts->callBulkAction(ApproveSelected::class, [$post]))->toThrow($says(PostResource::class, ApproveSelected::class, 'on a selection: add it to toolbarActions()'))
        ->and(fn () => $posts->callResourceAction(RemindPendingReaders::class))->toThrow($says(PostResource::class, RemindPendingReaders::class, 'above its list: add it to indexHeaderActions() or toolbarActions()'))
        ->and(fn () => $tags->callAction(MarkAsSpam::class, Tag::query()->firstOrFail()))->toThrow($says(PostTags::class, MarkAsSpam::class, 'on a record: add it to recordActions()'))
        ->and(fn () => $desk->callPageAction(SettingsPage::class, ClearMyDrafts::class))->toThrow($says(SettingsPage::class, ClearMyDrafts::class, 'in its header: add it to headerActions()'));

    $posts->callAction(Publish::class, 0)->assertNotFound();
    $posts->callAction('mark-as-spam', $post)->assertNotFound();
});

it("shows a shared preview's link on the page that the run leads to, and keeps it nowhere", function () {
    actAs(Role::Editor);
    $draft = Post::query()->findOrFail(5);
    $kept = DB::table('notifications')->count();

    postJson("/admin/forge/posts/{$draft->id}/actions/share-preview")->assertRedirect();

    expect(session('inertia.flash_data.revealedValues.values.0'))->toMatchArray(['label' => 'Link'])
        ->and(session('inertia.flash_data.toasts'))->toBeNull();
    $logged = DB::table('halogen_activity_log')->where('event', 'share-preview')->get();
    expect($logged)->toHaveCount(1)->and(json_encode($logged))->not->toContain('signature')
        ->and(DB::table('notifications')->count())->toBe($kept);
});
