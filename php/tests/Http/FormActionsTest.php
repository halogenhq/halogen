<?php

declare(strict_types=1);

use Halogen\Tests\DeskTestCase;
use Halogen\Tests\Fixtures\Desk\RoundFee;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(DeskTestCase::class);

it('runs an action beside a field for a user who sees the field', function () {
    $post = dossier(['fee' => '80.00', 'author_id' => user('writer', 'writer@example.com')->id]);
    $run = fn () => postJson('/desk/dossiers/form-actions/round-fee', ['action' => 'update', 'key' => $post->id, 'state' => ['fee' => '79.6']]);

    actingAs(user('admin'));
    $page = get("/desk/dossiers/{$post->id}/edit")->assertOk();
    expect($page->inertiaProps('formActions'))->toBe(['round-fee' => [], 'quote-fee' => []])
        ->and($page->inertiaProps('resource.form.components.1.suffixActions.0.name'))->toBe('round-fee')
        ->and($page->inertiaProps('resource.form.components.1.hintActions.0.transform'))->toBe(['type' => 'copy', 'field' => 'fee']);
    $run()->assertOk()->assertJsonPath('state.fee', '80.00');

    Session::flush();
    actingAs(user('editor', 'editor@example.com'));
    expect(get("/desk/dossiers/{$post->id}/edit")->assertOk()->inertiaProps('formActions'))->toBe([]);
    $run()->assertNotFound();
});

it('asks for the password before an action that requires it', function () {
    RoundFee::$asksForPassword = true;
    $post = dossier(['fee' => '80.00', 'author_id' => user('writer', 'writer@example.com')->id]);
    $url = '/desk/dossiers/form-actions/round-fee';
    $body = ['action' => 'update', 'key' => $post->id, 'state' => ['fee' => '79.6']];
    actingAs(user('admin'));

    expect(get("/desk/dossiers/{$post->id}/edit")->assertOk()->inertiaProps('resource.form.components.1.suffixActions.0.requiresPasswordConfirmation'))->toBeTrue();
    from("http://localhost/desk/dossiers/{$post->id}/edit")->postJson($url, $body)->assertStatus(423);
    post('/desk/confirm-password', ['password' => 'secret-password'])->assertRedirect("http://localhost/desk/dossiers/{$post->id}/edit");
    postJson($url, $body)->assertOk()->assertJsonPath('state.fee', '80.00');
})->after(fn () => RoundFee::$asksForPassword = false);

it('hands an action what its modal collects, once it is valid', function () {
    $post = dossier(['fee' => '80.00', 'author_id' => user('writer', 'writer@example.com')->id]);
    $run = fn (array $input) => postJson('/desk/dossiers/form-actions/quote-fee', ['action' => 'update', 'key' => $post->id, 'state' => ['fee' => '80.00'], ...$input]);
    actingAs(user('admin'));

    $action = get("/desk/dossiers/{$post->id}/edit")->assertOk()->inertiaProps('resource.form.components.1.suffixActions.1');
    expect(data_get($action, 'schema.0.name'))->toBe('hours')->and(data_get($action, 'modalWidth'))->toBe('2xl');

    $run([])->assertUnprocessable()->assertJsonValidationErrors('hours');
    $run(['input' => ['hours' => 0]])->assertUnprocessable()->assertJsonValidationErrors('hours');
    $run(['input' => ['hours' => 3]])->assertOk()->assertJsonPath('state.fee', '120.00')->assertJsonPath('notification.title', 'Quoted 3 hours');
    expect($post->refresh()->fee)->toEqual('80.00');
});
