<?php

declare(strict_types=1);

use Halogen\Tests\AgendaTestCase;
use Halogen\Tests\Fixtures\Agenda\Talk;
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
        ->and($page['record'] ?? [])->not->toHaveKey('fee')->and((string) json_encode($page))->not->toContain('Money');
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
