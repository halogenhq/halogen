<?php

declare(strict_types=1);

use Halogen\Events\ActionRan;
use Halogen\Events\ResourceActionRan;
use Halogen\Tests\AgendaTestCase;
use Halogen\Tests\Fixtures\Agenda\Talk;
use Halogen\Tests\Fixtures\Agenda\TalkResource;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(AgendaTestCase::class);

/** @param array<string, mixed> $attributes */
function talk(array $attributes = []): Talk
{
    return Talk::query()->create(['title' => 'Rust', 'room' => 'Attic', 'review' => 'Fine', ...$attributes])->refresh();
}

/** @return array<string, array<string, mixed>> The fields that a talk's page shows, by their names. */
function talkFields(string $url, string $definition): array
{
    return shownFields(data_get(wire(propsOf(get($url), $definition)), 'resource.form.components'));
}

it('passes the boot check', function () {
    /** @var AgendaTestCase $this */
    $this->assertPanelBoots('agenda');
});

it('neither asks for nor writes the fields of a hidden section', function () {
    actingAs(user('admin'));
    postJson('/agenda/talks', ['title' => 'Rust', 'is_remote' => true, 'level' => 'basic', 'fee' => 5, 'sponsor' => 'Acme'])->assertJsonValidationErrors(['link'])->assertJsonMissingValidationErrors(['room', 'review']);

    $talk = talk(['room' => 'Attic']);
    patchJson("/agenda/talks/{$talk->id}", ['title' => 'Go', 'is_remote' => true, 'link' => 'https://example.com', 'room' => 'Taken over', 'level' => 'basic', 'fee' => 5, 'sponsor' => 'Acme', 'review' => 'Good'])->assertRedirect();
    expect($talk->refresh()->only('title', 'link', 'room', 'review'))->toBe(['title' => 'Go', 'link' => 'https://example.com', 'room' => 'Attic', 'review' => 'Good']);

    patchJson("/agenda/talks/{$talk->id}", ['title' => 'Go', 'is_remote' => false, 'room' => '', 'level' => 'basic', 'fee' => 5, 'sponsor' => 'Acme', 'review' => 'Good'])->assertJsonValidationErrors(['room']);
    postJson('/agenda/talks', ['title' => 'New', 'is_remote' => false, 'room' => 'Hall', 'level' => 'basic', 'fee' => 5, 'sponsor' => 'Acme', 'review' => 'Never read'])->assertRedirect();
    expect(Talk::query()->latest('id')->firstOrFail()->review)->toBe('');
});

it('keeps a tab that the policy hides from the page, the record and the write', function () {
    actingAs(user('editor'));
    [$basic, $expert] = [talk(['fee' => 7, 'sponsor' => 'Acme']), talk(['level' => 'expert', 'fee' => 90])];

    $page = wire(propsOf(get("/agenda/talks/{$basic->id}/edit"), 'ResourcesEditProps'));
    $fields = shownFields(data_get($page, 'resource.form.components'));
    expect($fields)->toHaveKey('fee')->and($fields)->not->toHaveKey('sponsor')->and($fields['fee'] ?? [])->not->toHaveKey('visibleTo')
        ->and($page['record'] ?? [])->toHaveKey('fee', 7)->and($page['record'] ?? [])->not->toHaveKey('sponsor')
        ->and((string) json_encode($page))->not->toContain('Sponsor');

    $page = wire(propsOf(get("/agenda/talks/{$expert->id}/edit"), 'ResourcesEditProps'));
    expect(shownFields(data_get($page, 'resource.form.components')))->not->toHaveKey('fee')
        ->and($page['record'] ?? [])->not->toHaveKey('fee')->and((string) json_encode($page))->not->toContain('"Money"');
    patchJson("/agenda/talks/{$expert->id}", ['title' => 'Go', 'is_remote' => false, 'room' => 'Hall', 'level' => 'expert', 'review' => 'Good', 'fee' => -3, 'sponsor' => 'Mine'])->assertRedirect();
    expect($expert->refresh()->only('title', 'fee', 'sponsor'))->toBe(['title' => 'Go', 'fee' => 90, 'sponsor' => '']);

    // The policy decides on each record, and a new talk has none.
    $fields = talkFields('/agenda/talks/create', 'ResourcesCreateProps');
    expect($fields)->not->toHaveKey('fee')->and($fields['review']['hiddenOn'] ?? null)->toBe(['create']);
    Session::flush();
    actingAs(user('admin', 'root@example.com'));
    expect(talkFields("/agenda/talks/{$expert->id}/edit", 'ResourcesEditProps'))->toHaveKeys(['fee', 'sponsor', 'review'])
        ->and(json_encode(wire(propsOf(get('/agenda/talks/create'), 'ResourcesCreateProps'))))->toContain('Sponsored');
});

it('gives each field the conditions of the layouts around it', function () {
    actingAs(user('admin'));
    $fields = talkFields('/agenda/talks/create', 'ResourcesCreateProps');
    $isRemote = ['op' => 'isTrue', 'field' => 'is_remote'];

    expect($fields['room']['hiddenWhen'] ?? null)->toEqual($isRemote)
        ->and($fields['link']['visibleWhen'] ?? null)->toEqual(['op' => 'and', 'exprs' => [['op' => 'filled', 'field' => 'title'], $isRemote]]);
});

it('runs a step\'s hook once its shown fields are valid', function () {
    actingAs(user('editor'));
    $next = fn (string $only, array $values) => postJson('/agenda/workshops', $values, ['Precognition' => 'true', 'Precognition-Validate-Only' => $only]);
    $state = fn (mixed $header): mixed => json_decode(rawurldecode(is_string($header) ? $header : ''), true);

    $passed = $next('title,is_remote', ['title' => 'Rust', 'is_remote' => false])->assertNoContent()->assertHeader('Precognition-Success', 'true')->assertHeader('Precognition', 'true');
    expect($state($passed->headers->get('Halogen-Form-State')))->toBe(['state' => ['room' => 'Main hall', 'capacity' => 40]]);
    $remote = $next('link,title,is_remote', ['title' => 'Rust', 'is_remote' => true, 'link' => 'x'])->assertNoContent();
    expect($state($remote->headers->get('Halogen-Form-State')))->toBe(['state' => ['room' => 'Main hall', 'capacity' => 500]]);

    $next('title,is_remote', ['title' => '', 'is_remote' => false])->assertJsonValidationErrors('title')->assertHeaderMissing('Halogen-Form-State');
    $next('title,is_remote', ['title' => 'Closed', 'is_remote' => false])->assertJsonValidationErrors(['title' => 'No room is left for this one.'])->assertHeader('Precognition', 'true');
    // A field alone, the step without the one that its condition shows, and the step after it.
    foreach (['title', 'title,is_remote,room', 'room,capacity'] as $only) {
        $next($only, ['title' => 'Rust', 'is_remote' => false, 'room' => 'Hall', 'capacity' => 9])->assertNoContent()->assertHeaderMissing('Halogen-Form-State');
    }
    $next('title,is_remote', ['title' => 'Rust', 'is_remote' => true])->assertNoContent()->assertHeaderMissing('Halogen-Form-State');
    expect(Talk::query()->count())->toBe(0);
});

it('gives the modal of an action what the layouts give a form', function () {
    $talk = talk();
    actingAs(user('editor'));
    $url = "/agenda/talks/{$talk->id}/actions/plan";
    $live = fn (string $only, array $values) => postJson($url, $values, ['Precognition' => 'true', 'Precognition-Validate-Only' => $only]);

    $actions = data_get(wire(propsOf(get('/agenda/talks'), 'ResourcesIndexProps')), 'resource.table.recordActions.0.schema');
    $fields = shownFields($actions);
    expect(array_keys($fields))->toEqualCanonicalizing(['title', 'is_remote', 'room', 'link'])
        ->and($fields['room']['hiddenWhen'] ?? null)->toEqual(['op' => 'isTrue', 'field' => 'is_remote'])
        ->and((string) json_encode($actions))->not->toContain('Money')->toContain('On another page');

    postJson($url, ['title' => 'Go', 'is_remote' => true])->assertOnlyJsonValidationErrors('link');
    postJson($url, ['title' => 'Go', 'is_remote' => false])->assertOnlyJsonValidationErrors('room');
    postJson($url, ['title' => 'Go', 'is_remote' => true, 'link' => 'https://example.com', 'room' => 'Never read', 'fee' => 9])->assertRedirect();
    expect($talk->refresh()->only('title', 'link', 'room', 'fee'))->toBe(['title' => 'Go', 'link' => 'https://example.com', 'room' => 'Attic', 'fee' => 0]);

    $passed = $live('title,is_remote', ['title' => 'Go', 'is_remote' => false])->assertNoContent();
    expect(json_decode(rawurldecode((string) $passed->headers->get('Halogen-Form-State')), true))->toBe(['state' => ['room' => 'Go room']]);
    $live('title', ['title' => 'Go', 'is_remote' => false])->assertNoContent()->assertHeaderMissing('Halogen-Form-State');

    Session::flush();
    actingAs(user('admin', 'root@example.com'));
    postJson($url, ['title' => 'Go', 'is_remote' => true, 'link' => 'https://example.com'])->assertOnlyJsonValidationErrors('fee');
});

it('runs an action of a layout on what the user sees of the form', function () {
    $talk = talk();
    $run = fn (string $action, array $state, string|int|null $key = null) => postJson("/agenda/talks/form-actions/{$action}", $key === null ? ['action' => 'create', 'state' => $state] : ['action' => 'update', 'key' => $key, 'state' => $state]);
    Event::fake([ActionRan::class, ResourceActionRan::class]);
    actingAs(user('editor'));

    $page = wire(propsOf(get("/agenda/talks/{$talk->id}/edit"), 'ResourcesEditProps'));
    $review = collect((array) data_get($page, 'resource.form.components'))->firstWhere('heading', 'Review');
    expect(data_get($page, 'formActions'))->toEqual(['praise' => [], 'waive' => []])
        ->and(data_get($review, 'headerActions.0'))->toEqual(['name' => 'praise', 'label' => 'Praise', 'requiresConfirmation' => true, 'modalWidth' => 'md'])
        ->and(data_get($review, 'footerActions'))->toBe(['saveSection'])
        ->and(data_get(wire(propsOf(get('/agenda/talks/create'), 'ResourcesCreateProps')), 'formActions'))->toEqual([]);

    $run('praise', ['title' => 'Rust', 'sponsor' => 'Mine'], $talk->id)->assertOk()->assertExactJson([
        'state' => ['review' => 'Rust is fine'], 'notification' => ['status' => 'success', 'title' => 'No sponsor that you see.'], 'redirect' => '/agenda/talks',
    ]);
    Event::assertDispatched(ActionRan::class, fn (ActionRan $ran): bool => $ran->action === 'praise' && $ran->changes === [] && $talk->is($ran->record));
    $run('praise', [], $talk->id)->assertUnprocessable()->assertJsonPath('message', 'Name the talk first.');
    $run('praise', ['title' => 'Rust'], $talk->id)->assertTooManyRequests()->assertHeader('Retry-After')->assertSessionMissing('inertia.flash_data');
    expect($talk->refresh()->review)->toBe('Fine');

    // Hidden on the create page, kept from the user, no action of a form, and none at all.
    foreach (['praise', 'thank', 'delete', 'nope'] as $action) {
        $run($action, ['title' => 'Rust'])->assertNotFound();
    }
    $run('waive', [])->assertForbidden();
    $run('thank', [], $talk->id)->assertNotFound();
    $run('waive', [], talk(['level' => 'expert'])->id)->assertForbidden();
    $run('praise', ['title' => 'Rust'], 999)->assertNotFound();
    postJson('/agenda/talks/form-actions/praise', ['state' => []])->assertUnprocessable();

    Session::flush();
    actingAs(user('admin', 'root@example.com'));
    $run('thank', [])->assertOk()->assertExactJson(['state' => ['title' => 'Thanks']]);
    Event::assertDispatched(ResourceActionRan::class, fn (ResourceActionRan $ran): bool => $ran->action === 'thank');
    $run('waive', [], $talk->id)->assertServerError();
});

it('runs an action of a form through the test kit', function () {
    /** @var AgendaTestCase $this */
    $talk = talk();
    actingAs(user('editor'));
    $talks = $this->panel('agenda')->resource(TalkResource::class);

    $talks->callFormAction('praise', ['title' => 'Rust'], $talk)->assertOk()->assertJsonPath('state.review', 'Rust is fine');
    $talks->callFormAction('praise', ['title' => 'Rust'])->assertNotFound();
});

it('filters the days of a list by the zone that its page shows', function () {
    talk(['title' => 'Night', 'starts_at' => '2026-01-01 18:00:00']);
    talk(['title' => 'Day', 'starts_at' => '2026-01-01 05:00:00']);
    $member = user('editor');
    actingAs($member);
    $kept = fn (string $range): mixed => data_get(wire(propsOf(get("/agenda/talks?filter[starts_at]={$range}"), 'ResourcesIndexProps')), 'records.data.*.title');

    // The panel is in Hanoi's zone, seven hours ahead.
    expect($kept('2026-01-02..2026-01-02'))->toBe(['Night'])->and($kept('..2026-01-01'))->toBe(['Day']);
    $member->forceFill(['timezone' => 'UTC'])->save();
    expect($kept('2026-01-02..'))->toBe([])->and($kept('2026-01-01..2026-01-01'))->toBe(['Night', 'Day']);
});
