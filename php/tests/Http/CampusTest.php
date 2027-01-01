<?php

declare(strict_types=1);

use Halogen\Broadcasting\NavigationChanged;
use Halogen\Broadcasting\QueuedRunMoved;
use Halogen\Events\NotificationBroadcast;
use Halogen\Events\RecordsChanged;
use Halogen\Tests\CampusTestCase;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

uses(CampusTestCase::class);

beforeEach(fn () => Event::fake([NavigationChanged::class, NotificationBroadcast::class, QueuedRunMoved::class, RecordsChanged::class]));

/**
 * @param  array<mixed>  $sent
 * @return TestResponse<Response>
 */
function onCampus(string $path, array $sent = [], string $method = 'post', string $list = 'courses'): TestResponse
{
    return from("http://localhost/campus/forge/{$list}")->call($method, "/campus/forge/{$path}", $sent, files: array_filter($sent, fn (mixed $value): bool => $value instanceof UploadedFile), server: ['HTTP_IF_MATCH' => '*', 'HTTP_X_INERTIA' => 'true', 'HTTP_X_INERTIA_VERSION' => version('campus'), 'HTTP_X_SOCKET_ID' => SOCKET]);
}

/** @param list<string> $rows */
function lessonSheet(string $list, array $rows): void
{
    onCampus("{$list}/imports", ['file' => UploadedFile::fake()->createWithContent('lessons.csv', implode("\n", ['Title,Slug', ...$rows]))], list: $list)->assertRedirect("http://localhost/campus/forge/{$list}")->assertSessionHasNoErrors();
}

function me(): Editor
{
    $user = Auth::user();
    assert($user instanceof Editor);

    return $user;
}

/** The path of the only action in the only toast. */
function offered(string $name): string
{
    return substr(offeredByToast($name), strlen('http://localhost/campus/forge/'));
}

/** @return list<array{string, list<int|string>}> The resource and the keys of each change, since the last time. */
function announced(): array
{
    $told = array_map(fn (RecordsChanged $event): array => [$event->resource, $event->keys], changes());
    Event::fake([RecordsChanged::class]);

    return $told;
}

it('runs a queued action on a nested list under its parent alone', function () {
    config(['queue.default' => 'database']);
    $forge = academy('chief');
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    [$own, $other] = [lesson($rust), lesson($go)];

    onCampus("courses/{$rust->id}/lessons/bulk-actions/mark-lessons", ['all' => true, 'input' => []])->assertSessionHasNoErrors();
    work();
    expect($own->refresh()->done)->toBeTrue()->and($other->refresh()->done)->toBeFalse();

    foreach ([fn () => $go->update(['secret' => true]), fn () => $go->delete()] as $lost) {
        become('chief');
        $go->refresh()->update(['secret' => false]);
        onCampus("courses/{$go->id}/lessons/bulk-actions/mark-lessons", ['keys' => ['intro'], 'input' => []])->assertSessionHasNoErrors();
        $lost();
        me()->forceFill(['role' => 'editor'])->save();
        work();
        expect($other->refresh()->done)->toBeFalse()->and(DB::table('jobs')->count())->toBe(0);
    }
});

it('exports a nested list under its parent alone', function () {
    config(['queue.default' => 'database']);
    $forge = academy('chief');
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    lesson($rust);
    lesson($go, 'channels');
    $list = "courses/{$go->id}/lessons";

    expect(streamed(onCampus("{$list}/exports", list: $list)))->toBe([['Title', 'Slug'], ['Channels', 'channels']]);
    onCampus("{$list}/exports", ['format' => 'xlsx'], list: $list)->assertRedirect();
    work();
    $file = fileOf(me());
    expect($file)->toContain("/campus/forge/{$list}/exports/");
    get($file)->assertOk();
    get(str_replace("courses/{$go->id}/", "courses/{$rust->id}/", $file))->assertNotFound();

    me()->notifications()->delete();
    onCampus("{$list}/exports", ['format' => 'xlsx'], list: $list)->assertRedirect();
    $go->update(['secret' => true]);
    me()->forceFill(['role' => 'editor'])->save();
    work();
    expect(me()->notifications()->count())->toBe(0);
    get($file)->assertForbidden();
});

it('imports into a nested list under its parent alone', function () {
    $forge = academy('chief');
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    $kept = lesson($rust, attributes: ['title' => 'Why Rust']);
    $list = "courses/{$go->id}/lessons";

    lessonSheet($list, ['Why Go,intro', 'A title that is much too long,long']);
    expect($go->lessons()->pluck('title', 'slug')->all())->toBe(['intro' => 'Why Go'])->and($kept->refresh()->title)->toBe('Why Rust')->and($rust->lessons()->count())->toBe(1);
    $failures = fileOf(me());
    expect($failures)->toContain("/campus/forge/{$list}/imports/");
    expect(rowsOf((string) get($failures)->assertOk()->getContent())[1][1])->toBe('long');
    get(str_replace("courses/{$go->id}/", "courses/{$rust->id}/", $failures))->assertNotFound();

    config(['queue.default' => 'database']);
    lessonSheet($list, ['Channels,channels']);
    $go->update(['secret' => true]);
    me()->forceFill(['role' => 'editor'])->save();
    me()->notifications()->delete();
    foreach (range(1, 4) as $try) {
        work();
        Date::setTestNow(now()->addMinutes(5));
    }
    expect($go->lessons()->pluck('slug')->all())->toBe(['intro']);
    get($failures)->assertForbidden();

    $retry = substr(textOf(data_get(told(me()), 'actions.0.runUrl')), strlen('/campus/forge/'));
    expect($retry)->toStartWith("{$list}/imports/retry/");
    onCampus($retry)->assertForbidden();
    onCampus(str_replace("courses/{$go->id}/", "courses/{$rust->id}/", $retry))->assertNotFound();
    become('chief');
    onCampus($retry)->assertRedirect();
    work();
    expect($go->lessons()->pluck('slug')->sort()->values()->all())->toBe(['channels', 'intro'])->and($rust->lessons()->count())->toBe(1);
});

it('exports and queues from a lens, over its records alone', function () {
    config(['queue.default' => 'database']);
    $forge = academy('chief');
    [$open, $draft] = [course($forge, attributes: ['stage' => 'open']), course($forge, 'Go')];
    $theirs = course(publication('mill'), 'Theirs', ['stage' => 'open']);
    $lens = 'courses/lenses/open-courses';

    expect(streamed(onCampus("{$lens}/exports", list: $lens)))->toBe([['Title', 'Stage'], ['Rust', 'open']]);
    onCampus("{$lens}/exports", ['format' => 'xlsx'], list: $lens)->assertRedirect();
    onCampus("{$lens}/bulk-actions/close-courses", ['all' => true, 'input' => []], list: $lens)->assertSessionHasNoErrors();
    work();
    expect($open->refresh()->stage)->toBe('closed')->and($draft->refresh()->stage)->toBe('draft')->and($theirs->refresh()->stage)->toBe('open');
    get(textOf(collect(me()->notifications()->get())->map(fn ($message) => data_get($message->data, 'actions.0.url'))->filter()->sole()))->assertOk();
});

it('exports the trash that the list shows', function () {
    $forge = academy('chief');
    course($forge);
    trashed($forge, 'Gone');

    expect(array_column(streamed(onCampus('courses/exports')), 0))->toBe(['Title', 'Rust'])
        ->and(array_column(streamed(onCampus('courses/exports', ['query' => 'filter[trashed]=0'])), 0))->toBe(['Title', 'Gone']);
});

it('tells the open pages of a nested write under its parent, to those who may view it', function () {
    $forge = academy('chief');
    [$rust, $go] = [course($forge), course($forge, 'Go', ['secret' => true])];
    [$lesson, $hidden] = [lesson($rust), lesson($go)];

    onCampus("courses/{$rust->id}/lessons/intro", ['title' => 'Again', 'slug' => 'intro'], 'patch')->assertSessionHasNoErrors();
    expect(heardOn(changes()[0]))->toContain("private-halogen.campus.forge.courses;{$rust->id};lessons")
        ->and(announced())->toHaveCount(1);
    foreach (["courses;{$rust->id};lessons", "courses;{$go->id};lessons", "courses;{$rust->id};lessons.{$lesson->id}"] as $channel) {
        subscribe("private-halogen.campus.forge.{$channel}", '/campus/forge')->assertOk();
    }
    become('editor');
    subscribe("private-halogen.campus.forge.courses;{$rust->id};lessons", '/campus/forge')->assertOk();
    foreach (["courses;{$go->id};lessons", 'courses;999;lessons', 'lessons', "courses;{$rust->id};lessons.{$hidden->id}", "courses;{$go->id};lessons.{$hidden->id}"] as $channel) {
        subscribe("private-halogen.campus.forge.{$channel}", '/campus/forge')->assertForbidden();
    }
});

it('tells the open pages of a delete, a restore, an undo, a deletion for good and a record\'s own page', function () {
    $forge = academy('chief');
    $course = course($forge);
    $told = [['courses', [$course->id]]];

    onCampus("courses/{$course->id}/actions/delete")->assertSessionHasNoErrors();
    expect(announced())->toBe($told);
    onCampus(offered('restore'))->assertSessionHasNoErrors();
    expect(announced())->toBe($told)->and(Course::query()->find($course->id))->not->toBeNull();

    toasted();
    onCampus("courses/{$course->id}/actions/open")->assertSessionHasNoErrors();
    expect(announced())->toBe($told);
    onCampus(offered('undo'))->assertSessionHasNoErrors();
    expect(announced())->toBe($told)->and($course->refresh()->stage)->toBe('draft');

    onCampus("courses/{$course->id}/invite", ['title' => 'Rust 2', 'invite_code' => null], 'patch')->assertSessionHasNoErrors();
    expect(announced())->toBe($told);
    $course->refresh()->delete();
    onCampus("courses/{$course->id}/actions/force-delete")->assertSessionHasNoErrors();
    expect(announced())->toBe($told)->and(Course::withTrashed()->find($course->id))->toBeNull();
});

it('counts a nested list\'s records under its parent, and those of every parent in reach elsewhere', function () {
    $forge = academy('chief');
    [$rust, $go] = [course($forge), course($forge, 'Go')];
    lesson($rust);
    lesson($go);
    lesson($go, 'channels');
    lesson(course(publication('mill')));
    lesson(trashed($forge, 'Gone'));
    $figures = fn (string $path): mixed => data_get(wire(propsOf(get("/campus/forge/{$path}"), 'ResourcesIndexProps')), 'widget:lesson-figures.stats.*.value');

    expect($figures("courses/{$go->id}/lessons"))->toBe([2, 2])->and($figures('courses'))->toBe([3, 2])->and($figures('courses/lenses/open-courses'))->toBe([3, 2]);
});

it('takes an upload for a record\'s own page from those who may save it', function () {
    $forge = academy();
    [$course, $secret] = [course($forge), course($forge, 'Go', ['secret' => true])];
    $upload = fn (string $page, string $field = 'cover'): TestResponse => post("/campus/forge/uploads?page={$page}&field={$field}", ['file' => sent(png())], ['Accept' => 'application/json']);

    $token = $upload("courses/{$course->id}/cover")->assertOk()->json('token');
    onCampus("courses/{$course->id}/cover", ['cover' => $token], 'patch')->assertSessionHasNoErrors();
    expect($course->refresh()->cover)->toMatch('#^covers/.+\.png$#');
    Storage::disk('local')->assertExists((string) $course->cover);

    onCampus("courses/{$course->id}/cover", ['cover' => 'covers/another.png'], 'patch')->assertSessionHasErrors('cover');
    $upload("courses/{$course->id}/cover", 'title')->assertNotFound();
    $upload('courses/999/cover')->assertNotFound();
    $upload("courses/{$secret->id}/cover")->assertForbidden();
    become('intern');
    $upload("courses/{$course->id}/cover")->assertForbidden();
});
