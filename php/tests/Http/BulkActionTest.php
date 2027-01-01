<?php

declare(strict_types=1);

use Halogen\Events\BulkActionRan;
use Halogen\Tests\DeskTestCase;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\Status;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;

uses(DeskTestCase::class);

/**
 * @param  array<string, mixed>  $selection
 * @return TestResponse<Response>
 */
function runOn(string $action, array $selection, string $query = ''): TestResponse
{
    return from('/desk/stories?page=1')->post("/desk/stories/bulk-actions/{$action}{$query}", $selection, ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk')]);
}

/** @return list<string> */
function published(): array
{
    return array_values(Post::query()->where('status', Status::Published)->orderBy('id')->get()->map(fn (Post $post): string => $post->title)->all());
}

it('asks for each record, and says what it left', function () {
    $batches = [];
    Event::listen(function (BulkActionRan $ran) use (&$batches): void {
        $batches[] = $ran->batch;
    });
    $posts = [article(['title' => 'One']), article(['title' => 'Skipped']), article(['title' => 'Failing']), article(['title' => 'Out', 'status' => Status::Published]), article(['title' => 'Secret']), article(['title' => 'Two'])];
    actingAs(user('admin'));
    $props = wire(propsOf(get('/desk/stories'), 'ResourcesIndexProps'));
    expect(data_get($props, "bulkActions.{$posts[0]->id}"))->toBe(['publish-selected', 'publish-together', 'digest', 'clippings', 'delete'])
        ->and(data_get($props, "bulkActions.{$posts[3]->id}"))->toBe(['publish-together', 'digest', 'clippings', 'delete'])
        ->and(data_get($props, "recordVersions.{$posts[0]->id}"))->toBeString();

    runOn('publish-selected', ['keys' => keysOf(...$posts), 'input' => []])->assertStatus(302)->assertRedirect('/desk/stories?page=1');
    expect(toasted())->toBe([
        'status' => 'warning',
        'title' => 'Publish selected: done for 2, skipped 4',
        'body' => 'Skipped skipped: Already in print. Failing failed: The feed is down. 2 skipped.',
    ])->and(published())->toBe(['One', 'Out', 'Two']);
    expect($batches)->toHaveCount(2)->and(array_unique($batches))->toHaveCount(1);

    Session::flush();
    actingAs(user('proofreader', 'proof@example.com'));
    runOn('publish-selected', ['keys' => keysOf(article(['title' => 'New']))]);
    expect(toasted())->toBe(['status' => 'danger', 'title' => 'Publish selected: done for 0, skipped 1', 'body' => 'New skipped: Proofreaders publish no posts.']);
});

it('writes every record or none', function () {
    $posts = [article(['title' => 'One']), article(['title' => 'Skipped']), article(['title' => 'Failing']), article(['title' => 'Two'])];
    actingAs(user('admin'));

    runOn('publish-together', ['keys' => keysOf(...$posts), 'versions' => array_fill_keys(keysOf(...$posts), '*')]);
    expect(toasted())->toBe([
        'status' => 'danger',
        'title' => 'Held back.',
        'body' => '2 not attempted: The feed is down. Skipped skipped: Already in print. Failing failed: The feed is down.',
    ])->and(published())->toBe([]);

    runOn('publish-together', ['keys' => keysOf($posts[0], $posts[3]), 'versions' => array_fill_keys(keysOf($posts[0], $posts[3]), '*')]);
    expect(toasted())->toBe(['status' => 'success', 'title' => 'All out.'])->and(published())->toBe(['One', 'Two']);
});

it('leaves a record that changed since the user selected it', function () {
    $post = article(['title' => 'One']);
    actingAs(user('admin'));
    $version = data_get(wire(propsOf(get('/desk/stories'), 'ResourcesIndexProps')), "recordVersions.{$post->id}");
    $post->forceFill(['title' => 'Changed'])->save();

    runOn('publish-together', ['keys' => keysOf($post), 'versions' => [$post->id => $version]]);
    expect(toasted()['body'])->toBe('Changed skipped: changed since you selected it.')->and(published())->toBe([]);
    runOn('publish-together', ['keys' => keysOf($post), 'versions' => ['0' => '*']]);
    expect(toasted()['body'])->toBe('Changed skipped: changed since you selected it.')->and(published())->toBe([]);
    runOn('publish-together', ['keys' => keysOf($post)]);
    expect(toasted()['title'])->toBe('This page is out of date, so nothing was changed. Reload it and try again.')->and(published())->toBe([]);
    runOn('publish-together', ['all' => true]);
    expect(toasted()['title'])->toBe('Select the records on this page. This action can\'t run on every match at once.');
});

it('runs once on the records that the user may run it on', function () {
    $posts = [article(['title' => 'One']), article(['title' => 'Two']), article(['title' => 'Secret'])];
    actingAs(user('admin'));

    runOn('digest', ['keys' => keysOf(...$posts), 'input' => ['url' => '']])->assertSessionHasErrors(['url']);
    runOn('digest', ['all' => true, 'input' => ['url' => 'A']], '?search=o');
    expect(toasted()['title'])->toBe('Digest of 2.')->and(Post::query()->orderBy('id')->pluck('title')->all())->toBe(['A One', 'A Two', 'Secret']);
    runOn('digest', ['keys' => keysOf(...$posts), 'input' => ['url' => 'fail']]);
    expect(toasted())->toBe(['status' => 'danger', 'title' => 'Digest: done for 0, skipped 3', 'body' => '1 skipped. A One, A Two failed: The feed is down.'])
        ->and(Post::query()->where('title', 'like', 'fail%')->exists())->toBeFalse();
    runOn('digest', ['keys' => keysOf(...$posts), 'input' => ['url' => 'quiet']]);
    expect(toasted()['title'])->toBe('Digest: done for 2, skipped 1');
});

it('makes one file of the records that the user may take, and says which it left', function () {
    $ran = [];
    Event::listen(function (BulkActionRan $event) use (&$ran): void {
        $ran[] = [$event->action, $event->batch];
    });
    $posts = [article(['title' => 'One']), article(['title' => 'Two']), article(['title' => 'Secret'])];
    actingAs(user('admin'));
    $linkOf = fn (TestResponse $run): string => (string) $run->assertStatus(409)->headers->get('X-Inertia-Location');

    runOn('clippings', ['keys' => keysOf(...$posts), 'input' => ['url' => '']])->assertSessionHasErrors(['url']);
    $link = $linkOf(runOn('clippings', ['keys' => keysOf(...$posts), 'input' => ['url' => 'a secret']]));
    expect(toasted())->toBe(['status' => 'warning', 'title' => 'Clippings: done for 2, skipped 1', 'body' => '1 skipped.'])->and($ran)->toBe([]);
    $kept = Cache::get('halogen-download:'.hash('sha256', (string) preg_replace('~^.*/downloads/(\w+)\?.*$~', '$1', $link)));
    expect(is_string($kept) && ! str_contains($kept, 'a secret'))->toBeTrue();
    get(str_replace('signature=', 'signature=0', $link))->assertForbidden();
    expect(get($link)->assertOk()->assertDownload('clippings.txt')->streamedContent())->toBe('One,Two: a secret')
        ->and(array_column($ran, 0))->toBe(['clippings', 'clippings'])->and(array_unique(array_column($ran, 1)))->toHaveCount(1);
    get($link)->assertNotFound();

    $link = $linkOf(runOn('clippings', ['all' => true, 'input' => ['url' => 'x']], '?search=o'));
    article(['title' => 'Too late']);
    expect(Session::has('inertia.flash_data'))->toBeFalse()->and(get($link)->streamedContent())->toBe('One,Two: x');
});

it('makes no file where no record is left, or one was refused since', function () {
    Exceptions::fake();
    $posts = [article(['title' => 'One']), article(['title' => 'Two']), article(['title' => 'Secret'])];
    actingAs(user('admin'));
    $link = fn (string $url): string => (string) runOn('clippings', ['keys' => keysOf($posts[0], $posts[1]), 'input' => ['url' => $url]])->assertStatus(409)->headers->get('X-Inertia-Location');

    runOn('clippings', ['keys' => keysOf($posts[2]), 'input' => ['url' => 'x']])->assertRedirect('/desk/stories?page=1');
    expect(toasted())->toBe(['status' => 'danger', 'title' => 'Clippings: done for 0, skipped 1', 'body' => '1 skipped.']);

    get($link('fail'))->assertRedirect('/desk/stories?page=1');
    expect(toasted()['body'])->toBe('One, Two failed: The printer is down.');
    get($link('told'))->assertRedirect('/desk/stories?page=1');
    expect(toasted())->toBe(['status' => 'danger', 'title' => 'Nothing to print.']);
    get($link('none'))->assertServerError();

    $late = $link('x');
    $posts[1]->delete();
    get($late)->assertRedirect('/desk/stories?page=1');
    expect(toasted())->toBe(['status' => 'danger', 'title' => 'Clippings: done for 0, skipped 2', 'body' => 'One not attempted. 1 skipped.']);
});

it('answers an action that the toolbar does not hold as missing', function () {
    actingAs(user('admin'));
    foreach (['publish', 'sync-feed', 'nope'] as $action) {
        runOn($action, ['keys' => []])->assertNotFound();
    }
});

it('stops a run that takes the request too long', function () {
    $posts = [article(['title' => 'One']), article(['title' => 'Two']), article(['title' => 'Three'])];
    Event::listen(fn (BulkActionRan $ran) => Date::setTestNow(now()->addSeconds(15)));
    actingAs(user('admin'));
    Date::setTestNow(now());
    runOn('publish-selected', ['keys' => keysOf(...$posts), 'input' => []]);
    expect(toasted())->toBe(['status' => 'warning', 'title' => 'Publish selected: done for 2, skipped 1', 'body' => '1 not attempted: out of time.'])->and(published())->toBe(['One', 'Two']);
});

it('counts a record as done where the application fails to hear of it', function () {
    Exceptions::fake();
    Event::listen(BulkActionRan::class, fn () => throw new RuntimeException('The mailer is down.'));
    actingAs(user('admin'));

    runOn('publish-selected', ['keys' => keysOf(article(['title' => 'One']), article(['title' => 'Two'])), 'input' => []]);

    expect(toasted()['status'])->toBe('success')->and(published())->toBe(['One', 'Two']);
    Exceptions::assertReportedCount(2);
});
