<?php

declare(strict_types=1);

use Halogen\Tests\DeskTestCase;
use Halogen\Tests\Fixtures\Desk\Sign;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Crypt;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post as send;
use function Pest\Laravel\postJson;

uses(DeskTestCase::class);

beforeEach(function () {
    Sign::$seen = [];
    config(['app.debug' => false]);
});

/**
 * @param  array<string, mixed>  $input
 * @param  string|null  $only  The fields that a live validation names, or an empty text for all of them.
 * @return TestResponse<Response>
 */
function sign(Post $post, array $input, ?string $only = null, string $action = 'sign'): TestResponse
{
    $live = $only === null ? [] : ['Precognition' => 'true', ...($only === '' ? [] : ['Precognition-Validate-Only' => $only])];

    return postJson("/desk/stories/{$post->id}/actions/{$action}", $input, $live);
}

it('checks the fields of a modal that a live validation names, and runs nothing', function () {
    $post = article(['title' => 'Taken']);
    actingAs(user('admin'));

    $refused = sign($post, ['title' => 'Taken'], 'title')->assertUnprocessable()->assertHeader('Precognition', 'true')->assertHeaderMissing('Precognition-Success');
    expect($refused->json('errors'))->toHaveKeys(['title'])->toHaveCount(1);
    sign($post, ['title' => 'Same', 'note' => 'Same'], 'note')->assertJsonValidationErrors('note')->assertJsonMissingValidationErrors('current_password');
    sign($post, ['title' => 'Free'], 'title')->assertNoContent()->assertHeader('Precognition-Success', 'true')->assertCookieMissing('laravel_session');
    sign($post, ['title' => 'Free', 'current_password' => 'wrong'], '')->assertNoContent();
    postJson('/desk/stories/bulk-actions/digest', ['input' => ['url' => '']], ['Precognition' => 'true', 'Precognition-Validate-Only' => 'url'])->assertOnlyJsonValidationErrors('url');
    postJson('/desk/stories/actions/sync-feed', ['url' => 'nope'], ['Precognition' => 'true', 'Precognition-Validate-Only' => 'url'])->assertOnlyJsonValidationErrors('url');
    postJson("/desk/stories/{$post->id}/actions/delete", [], ['Precognition' => 'true'])->assertNoContent();
    postJson("/desk/stories/{$post->id}/actions/replicate", [], ['Precognition' => 'true'])->assertNoContent();

    expect(Sign::$seen)->toBe([])->and(Post::query()->pluck('title')->all())->toBe(['Taken']);
});

it('answers a live validation of an action that the user may not run as the run', function () {
    $post = article();
    actingAs(user('proofreader'));

    sign($post, ['title' => 'Free'], 'title')->assertForbidden()->assertHeader('Precognition', 'true');
    postJson("/desk/stories/{$post->id}/actions/sign/form-state", ['field' => 'title', 'state' => []])->assertForbidden();
    postJson('/desk/stories/actions/sync-feed', ['url' => 'x'], ['Precognition' => 'true'])->assertForbidden();
    Session::flush();
    actingAs(user('guest-writer', 'guest@example.com'));
    postJson('/desk/stories/bulk-actions/digest', ['input' => ['url' => 'x']], ['Precognition' => 'true'])->assertForbidden();
    postJson('/desk/stories/bulk-actions/digest/form-state', ['field' => 'url', 'state' => []])->assertForbidden();
});

it('counts the live requests of a modal with those of the pages, and no run', function () {
    $post = article();
    actingAs(user('admin'));
    foreach (range(1, 58) as $ignored) {
        sign($post, ['title' => 'Free'], 'title')->assertNoContent();
    }
    postJson("/desk/stories/{$post->id}/actions/sign/form-state", ['field' => 'title', 'state' => []])->assertOk();
    postJson('/desk/stories', ['title' => 'Free'], ['Precognition' => 'true', 'Precognition-Validate-Only' => 'title'])->assertNoContent();

    sign($post, ['title' => 'Free'], 'title')->assertTooManyRequests();
    postJson("/desk/stories/{$post->id}/actions/sign/form-state", ['field' => 'title', 'state' => []])->assertTooManyRequests();
    postJson('/desk/stories/bulk-actions/digest', ['input' => ['url' => 'x']], ['Precognition' => 'true'])->assertTooManyRequests();
    sign($post, ['title' => 'Free', 'current_password' => 'secret-password'])->assertRedirect();
});

it('changes a modal\'s fields as a live one changes, and writes nothing', function () {
    $post = article();
    actingAs(user('admin'));
    $change = fn (string $action, array $with) => postJson("/desk/stories/{$action}/form-state", $with);

    $change("{$post->id}/actions/sign", ['field' => 'title', 'state' => ['title' => ' New ', 'status' => 'draft']])->assertOk()->assertExactJson([
        'state' => ['note' => 'Draft: New', 'status' => 'published', 'due' => '2026-03-01T00:00:00Z', 'author_id' => 1],
    ])->assertCookieMissing('laravel_session');
    $change('bulk-actions/digest', ['field' => 'url', 'state' => ['url' => 'HTTPS://A.TEST']])->assertOk()->assertExactJson(['state' => ['url' => 'https://a.test']]);
    $change("{$post->id}/actions/sign", ['field' => 'note', 'state' => []])->assertNotFound();
    $change("{$post->id}/actions/nope", ['field' => 'title', 'state' => []])->assertNotFound();
    $change('actions/sync-feed', ['field' => 'url', 'state' => []])->assertNotFound();
    $change('99/actions/sign', ['field' => 'title', 'state' => []])->assertNotFound();

    expect($post->refresh()->title)->toBe('Rust in production');
});

it('locks a modal\'s field from a user who may not change it, with what it opens', function () {
    $post = article();
    actingAs($editor = user());
    $options = fn () => getJson("/desk/stories/{$post->id}/actions/sign/fields/author_id/options");
    $locked = function () use ($post): bool {
        $actions = collect((array) data_get(wire(propsOf(get("/desk/stories/{$post->id}/edit"), 'ResourcesEditProps')), 'headerActions'));
        $field = collect((array) data_get($actions->firstWhere('name', 'sign'), 'schema'))->firstWhere('name', 'author_id');

        return data_get($field, 'readOnly') === true;
    };

    $options()->assertForbidden();
    expect($locked())->toBeTrue();
    postJson("/desk/stories/{$post->id}/actions/sign/form-state", ['field' => 'title', 'state' => []])->assertOk()->assertJsonMissingPath('state.author_id');
    sign($post, ['title' => 'Mine', 'author_id' => $editor->id, 'current_password' => 'secret-password'])->assertRedirect();
    expect(Sign::$seen[0]->author_id)->toBeNull();

    Session::flush();
    actingAs($admin = user('admin', 'grace@example.com'));
    expect($options()->assertOk()->headers->getCookies())->toBe([])->and($locked())->toBeFalse();
    sign($post, ['title' => 'Theirs', 'author_id' => $admin->id, 'current_password' => 'secret-password'])->assertRedirect();
    expect(Sign::$seen[1]->author_id)->toBe($admin->id);
});

it('keeps the spaces of a modal\'s text that asks for it', function () {
    $post = article();
    actingAs(user());

    sign($post, ['title' => ' Signed ', 'note' => ' b ', 'current_password' => 'secret-password'])->assertRedirect();
    expect(Sign::$seen[0])->toHaveProperties(['title' => 'Signed', 'note' => ' b ']);
});

it('takes the current password in a modal, five tries a minute with those of the forms', function () {
    $post = article();
    actingAs(user());
    $input = fn (string $password): array => ['title' => 'Signed', 'current_password' => $password];

    // Neither a form with another error nor a blank password spends a try.
    sign($post, ['title' => '', 'current_password' => 'wrong'])->assertOnlyJsonValidationErrors('title');
    sign($post, ['title' => 'Signed'])->assertOnlyJsonValidationErrors('current_password');
    foreach (range(1, 4) as $ignored) {
        sign($post, $input('wrong'))->assertOnlyJsonValidationErrors('current_password');
    }
    expect(Sign::$seen)->toBe([]);
    sign($post, $input('secret-password'))->assertRedirect();
    sign($post, ['title' => 'Again', 'current_password' => 'secret-password'])->assertTooManyRequests()->assertHeader('Retry-After');

    send("/desk/stories/{$post->id}/actions/sign", ['title' => 'Again', 'current_password' => 'secret-password'], ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk')])
        ->assertTooManyRequests()->assertJsonPath('component', 'Halogen/Error')->assertJsonPath('flash.toasts.0.title', 'Too many attempts');
    expect($post->refresh()->title)->toBe('Signed')->and(Sign::$seen)->toHaveCount(1);
});

it('asks for the password of a download once, and keeps it nowhere', function () {
    $post = article();
    actingAs(user());

    sign($post, ['url' => 'x', 'current_password' => 'wrong'], action: 'signed-export')->assertOnlyJsonValidationErrors('current_password');
    $link = send("/desk/stories/{$post->id}/actions/signed-export", ['url' => 'x', 'current_password' => 'secret-password'], ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk')])->assertStatus(409);
    $url = (string) $link->headers->get('X-Inertia-Location');
    $kept = Cache::get('halogen-download:'.hash('sha256', (string) preg_replace('~^.*/action-downloads/(\w+)\?.*$~', '$1', $url)));
    $values = json_decode(Crypt::decryptString(is_string($kept) ? $kept : ''), true);
    expect(data_get($values, 'pending.values'))->toBe(['url' => 'x']);

    expect(get($url)->assertOk()->streamedContent())->toBe('Rust in production: x');
});
