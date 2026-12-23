<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Harbor\Pier;
use Halogen\Tests\HarborTestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;
use function Pest\Laravel\post;

uses(HarborTestCase::class);

it('locks the form while its condition holds over the saved record', function (string $column, mixed $value) {
    [$open, $closed] = [Pier::create(['name' => 'North', 'berths' => 4]), Pier::create(['name' => 'South', 'berths' => 4, $column => $value])];
    actingAs(user('admin'));

    $form = get("/harbor/piers/{$closed->id}/edit")->assertOk()->inertiaProps('resource.form');
    expect(data_get($form, 'locked'))->toBeTrue()
        ->and(data_get($form, 'components.*.component'))->toBe(['TextInput', 'TextInput', 'TextInput', 'ProgressEntry'])
        ->and(data_get($form, 'components.0.readOnly'))->toBeTrue()
        ->and(get("/harbor/piers/{$open->id}/edit")->inertiaProps('resource.form'))->not->toHaveKey('locked');

    patch("/harbor/piers/{$closed->id}", ['name' => 'Renamed', 'berths' => 9])->assertRedirect();
    patch("/harbor/piers/{$open->id}", ['name' => 'Closed', 'berths' => 9])->assertRedirect()->assertSessionHasNoErrors();
    expect($closed->fresh()?->only('name', 'berths'))->toBe($closed->only('name', 'berths'))
        ->and($open->fresh()?->only('name', 'berths'))->toBe(['name' => 'Closed', 'berths' => 9]);
})->with(['a field that the form writes' => ['name', 'Closed'], 'a column that no field writes' => ['taken', 101]]);

it('creates a record that its condition would lock', function () {
    actingAs(user('admin'));

    post('/harbor/piers', ['name' => 'Closed', 'berths' => 2])->assertSessionHasNoErrors();
    expect(Pier::sole()->name)->toBe('Closed');
});

it('moves the user menu and the bell to the sidebar of a panel without a top bar', function () {
    actingAs(user('admin'));
    $panel = get('/harbor/piers')->assertOk()->inertiaProps('panel');

    expect(data_get($panel, 'withoutTopbar'))->toBeTrue()
        ->and(data_get($panel, 'userMenu.position'))->toBe('sidebar')
        ->and(data_get($panel, 'databaseNotifications.position'))->toBe('sidebar');
});
