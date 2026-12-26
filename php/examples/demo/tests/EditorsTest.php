<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\AgendaItem;
use App\Models\Issue;
use App\Models\Meetup;
use App\Models\Post;
use App\Models\Publication;
use App\Models\User;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Storage;

use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patch;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;
use function Pest\Laravel\travel;

/** @return array<string, mixed> */
function meetupForm(Meetup $meetup): array
{
    return [
        'title' => $meetup->title,
        'starts_at' => $meetup->starts_at->toIso8601ZuluString(),
        'ends_at' => $meetup->ends_at?->toIso8601ZuluString(),
        'capacity' => $meetup->capacity,
        'reserved_seats' => $meetup->reserved_seats,
    ];
}

/** @return array{name: string, topic: string, minutes: int} */
function guest(string $name): array
{
    return ['name' => $name, 'topic' => 'Queues', 'minutes' => 30];
}

function draftOf(Publication $publication): Issue
{
    return Issue::query()->whereBelongsTo($publication)->whereNull('sent_at')->oldest('id')->firstOrFail();
}

it('writes a lineup with the photo of a speaker, and deletes the photo when the speaker leaves', function () {
    actAs(Role::Editor);
    $meetup = Meetup::query()->findOrFail(7);
    $photo = UploadedFile::fake()->image('Lan.jpg', 64, 64);
    $token = post('/admin/forge/uploads?resource=meetups&field=speakers.headshot&record=7', ['file' => $photo], ['Accept' => 'application/json'])->assertOk()->json('token');
    $edit = '/admin/forge/meetups/7';

    patch($edit, [...meetupForm($meetup), 'speakers' => [guest('Marco'), [...guest('Lan'), 'headshot' => $token]]])->assertSessionHasNoErrors();

    $speakers = $meetup->refresh()->speakers;
    $path = $speakers[1]['headshot'] ?? '';
    expect(array_column($speakers, 'name'))->toBe(['Marco', 'Lan'])->and($path)->toStartWith('speakers/');
    Storage::disk('public')->assertExists($path);

    patch($edit, [...meetupForm($meetup), 'speakers' => [guest('Marco')]])->assertSessionHasNoErrors();
    Storage::disk('public')->assertMissing($path);
});

it('refuses two speakers of one GitHub account, and a keynote without an email', function () {
    actAs(Role::Editor);
    $meetup = Meetup::query()->findOrFail(7);

    patch('/admin/forge/meetups/7', [...meetupForm($meetup), 'speakers' => [
        [...guest('Lan'), 'github' => 'lanphan'],
        [...guest('Marco'), 'github' => 'lanphan', 'keynote' => true],
    ]])->assertSessionHasErrors(['speakers.1.github', 'speakers.1.email']);
});

it("leaves another meetup's slot as it is when a form sends its key", function () {
    actAs(Role::Editor);
    $meetup = Meetup::query()->findOrFail(7);
    $others = AgendaItem::query()->where('meetup_id', '!=', 7)->oldest('id')->firstOrFail();
    $slots = $meetup->agendaItems()->orderBy('position')->get(['id', 'title', 'starts_at', 'minutes'])->toArray();

    patch('/admin/forge/meetups/7', [...meetupForm($meetup), 'agenda_items' => [...$slots, ['id' => $others->id, 'title' => 'Taken', 'starts_at' => '18:00', 'minutes' => 5]]]);

    expect($others->fresh()?->only('meetup_id', 'title'))->toBe($others->only('meetup_id', 'title'));
});

it('keeps the agenda from a moderator, who saves the rest of the meetup', function () {
    actAs(Role::Moderator);
    $meetup = Meetup::query()->findOrFail(7);
    $slots = $meetup->agendaItems()->orderBy('position')->get(['id', 'title', 'starts_at', 'minutes'])->toArray();

    patch('/admin/forge/meetups/7', [...meetupForm($meetup), 'capacity' => 90, 'agenda_items' => $slots])->assertSessionHasNoErrors();
    expect($meetup->refresh()->capacity)->toBe(90);

    patch('/admin/forge/meetups/7', [...meetupForm($meetup), 'agenda_items' => [...$slots, ['title' => 'Karaoke', 'starts_at' => '21:00', 'minutes' => 30]]]);
    expect($meetup->agendaItems()->count())->toBe(count($slots));
});

it('adds a touring speaker to every selected meetup, or to none', function () {
    actAs(Role::Moderator);
    [$open, $full] = Meetup::query()->oldest('id')->take(2)->get()->all();
    $before = $open->speakers;
    $full->forceFill(['speakers' => array_fill(0, 8, guest('Lan'))])->save();
    $url = '/admin/forge/meetups/bulk-actions/add-speakers-to-selected';

    postJson($url, ['keys' => [(string) $open->id, (string) $full->id], 'input' => ['speakers' => [guest('Hana')]]])->assertRedirect();
    expect($open->refresh()->speakers)->toBe($before);

    $full->forceFill(['speakers' => []])->save();
    postJson($url, ['keys' => [(string) $open->id, (string) $full->id], 'input' => ['speakers' => [guest('Hana')]]])->assertRedirect();
    expect(array_column($open->refresh()->speakers, 'name'))->toContain('Hana')->and(array_column($full->refresh()->speakers, 'name'))->toBe(['Hana']);
});

it('adds a speaker from the slide-over of a meetup', function () {
    actAs(Role::Moderator);
    $meetup = Meetup::query()->findOrFail(7);

    postJson('/admin/forge/meetups/7/actions/add-speakers', ['speakers' => []])->assertJsonValidationErrors('speakers');
    postJson('/admin/forge/meetups/7/actions/add-speakers', ['speakers' => [guest('Hana')]])->assertSessionHasNoErrors();

    expect(array_column($meetup->refresh()->speakers, 'name'))->toContain('Hana');
});

it("fills a story from the magazine's post, and from no other magazine's", function () {
    actAs(Role::Admin);
    $forge = Publication::query()->where('slug', 'forge')->firstOrFail();
    $issue = draftOf($forge);
    $own = Post::query()->whereBelongsTo($forge)->whereNotNull('excerpt')->firstOrFail();
    $foreign = Post::query()->whereNot('publication_id', $forge->id)->firstOrFail();
    $fill = fn (Post $post) => postJson('/admin/forge/issues/form-state', [
        'action' => 'update', 'key' => (string) $issue->id,
        'field' => 'sections.0.data.post_id',
        'state' => ['sections' => [['type' => 'story', 'data' => ['post_id' => $post->id, 'title' => '', 'summary' => '', 'url' => '']]]],
    ])->assertOk();

    expect($fill($own)->json('state'))->toMatchArray(['sections.0.data.title' => $own->title, 'sections.0.data.summary' => $own->excerpt])
        ->and($fill($foreign)->getContent())->not->toContain($foreign->title);
});

it("writes an issue's sections in order, with one sponsor at most", function () {
    actAs(Role::Admin);
    $issue = draftOf(Publication::query()->where('slug', 'forge')->firstOrFail());
    $sponsor = ['type' => 'sponsor', 'data' => ['name' => 'Anvil', 'url' => 'https://anvil.test', 'blurb' => 'Hosting.']];
    $heading = ['type' => 'heading', 'data' => ['content' => 'This week']];
    $save = fn (array $sections) => patch("/admin/forge/issues/{$issue->id}", formOf("/admin/forge/issues/{$issue->id}", ['sections' => $sections]));

    $save([$heading, $sponsor, $sponsor])->assertSessionHasErrors('sections');
    $save([['type' => 'heading', 'data' => ['content' => '']]])->assertSessionHasErrors('sections.0.data.content');
    $save([$sponsor, $heading])->assertSessionHasNoErrors();

    expect(array_column($issue->refresh()->sections, 'type'))->toBe(['sponsor', 'heading']);
});

it('draws the card of a meetup in a post, also once the meetup is called off, and nothing once it is deleted', function () {
    actAs(Role::Editor);
    $meetup = Meetup::query()->where('starts_at', '>', now())->whereNull('cancelled_at')->oldest('starts_at')->firstOrFail();
    $url = '/admin/forge/posts/fields/content/blocks/meetup-card';

    postJson($url, ['meetup_id' => 0])->assertJsonValidationErrors('meetup_id');
    expect(postJson($url, ['meetup_id' => $meetup->id])->assertOk()->json('preview'))->toContain(e($meetup->title));

    $meetup->forceFill(['cancelled_at' => now()])->save();
    expect(postJson("{$url}/preview", ['meetup_id' => $meetup->id])->assertOk()->json('preview'))->toContain('Called off');

    $meetup->delete();
    expect(postJson("{$url}/preview", ['meetup_id' => $meetup->id])->assertOk()->json('preview'))->toBe('');
});

it('shows the article with the card of its meetup on the View page', function () {
    actAs(Role::Editor);
    $meetup = Meetup::query()->where('starts_at', '>', now())->whereNull('cancelled_at')->oldest('starts_at')->firstOrFail();
    $post = Post::query()->whereBelongsTo(Publication::query()->where('slug', 'forge')->firstOrFail())->oldest('id')->firstOrFail();
    $post->forceFill(['content' => '<p>Join us.</p><div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:'.$meetup->id.'}"></div>'])->saveQuietly();

    expect(get("/admin/forge/posts/{$post->id}")->assertOk()->inertiaProps('record.content'))->toStartWith('<p>Join us.</p>')->toContain(e($meetup->title));
});

it('previews a post to whoever holds its link, for a day', function () {
    actAs(Role::Viewer);
    $post = Post::query()->whereBelongsTo(Publication::query()->where('slug', 'forge')->firstOrFail())->oldest('id')->firstOrFail();
    $post->forceFill(['title' => 'Draft & notes', 'content' => '<p>As you said.</p><script>steal()</script>'])->saveQuietly();
    $url = get("/admin/forge/posts/{$post->id}")->assertOk()->inertiaProps('actionStates.preview.url');
    assert(is_string($url));
    Auth::logout();

    get($url)->assertOk()->assertSee('<h1>Draft &amp; notes</h1>', escape: false)->assertSee('<p>As you said.</p>', escape: false)->assertDontSee('steal()');
    get(str_replace("/posts/{$post->id}/", '/posts/'.($post->id + 1).'/', $url))->assertForbidden();
    get("/posts/{$post->id}/preview")->assertForbidden();
    travel(1)->days();
    travel(1)->seconds();
    get($url)->assertForbidden();
});

it('finds a colleague to mention by name and by email', function () {
    actAs(Role::Editor);
    $colleague = User::query()->where('role', Role::Moderator)->oldest('id')->firstOrFail();
    $found = fn (string $search) => getJson('/admin/forge/posts/fields/content/mentions?search='.urlencode($search))->assertOk()->json('*.label');

    expect($found($colleague->name))->toContain($colleague->name)->and($found($colleague->email))->toContain($colleague->name);
});

it('opens the pages of each editor', function (string $page) {
    actAs(Role::Admin);
    get("/admin/forge/{$page}")->assertOk();
})->with(['meetups/7/agenda-items', 'meetups/7/agenda-items/22/edit', 'issues/create', 'meetups/create', 'posts/create', 'comments/1/edit']);
