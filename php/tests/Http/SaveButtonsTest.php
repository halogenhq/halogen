<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\SaveButton;
use Halogen\Form\TextInput;
use Halogen\Schema\Operation;
use Halogen\Tests\FestivalTestCase;
use Halogen\Tests\Fixtures\Festival\Festival;
use Halogen\Tests\Fixtures\Festival\FestivalResource;

use function Halogen\Form\field;
use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(FestivalTestCase::class);

beforeEach(function () {
    actingAs(user('editor'));
    app()->instance(FestivalResource::class, new class extends FestivalResource
    {
        public function form(Columns $festival): Form
        {
            return Form::make([
                TextInput::make($festival->title)->required(),
                TextInput::make($festival->notes)->disabledWhen(field($festival->minutes)->gte(90)),
                TextInput::make($festival->minutes)->integer()->maxValue(120),
                TextInput::make($festival->programme)->editableFor('negotiate')->visibleWhen(field($festival->minutes)->filled()),
            ])->saveButtons([
                SaveButton::make('open_doors')->set($festival->minutes, 90),
                SaveButton::make('overrun')->set($festival->minutes, 500),
                SaveButton::make('sign')->label('Sign it')->set($festival->programme, 'Signed'),
                SaveButton::make('settle')->set($festival->minutes, 60)->visibleFor('negotiate'),
                SaveButton::make('postpone')->set($festival->minutes, null)->hiddenOn(Operation::Create)->hiddenWhen(field($festival->notes)->blank()),
            ]);
        }
    });
});

/** @return list<string> */
function saveButtons(string $page): array
{
    /** @var list<string> */
    return data_get(get($page)->assertOk()->inertiaProps('resource'), 'form.saveButtons.*.name', []);
}

it('saves the form with what the button sets, by the rules of its fields', function () {
    postJson('/festival/festivals?_button=overrun', ['title' => ''])->assertUnprocessable()->assertOnlyJsonValidationErrors(['title', 'minutes']);
    // The value locks the notes, which were open when the user typed them.
    postJson('/festival/festivals?_button=open_doors', ['title' => 'Midsummer', 'notes' => 'Bring a coat', 'minutes' => 5])->assertRedirect();

    $festival = Festival::query()->sole();
    expect($festival->only('title', 'notes', 'minutes'))->toBe(['title' => 'Midsummer', 'notes' => 'Bring a coat', 'minutes' => 90]);
    patchJson("/festival/festivals/{$festival->id}?_button=open_doors", ['title' => 'Solstice', 'notes' => 'Changed'])->assertRedirect();
    expect($festival->refresh()->only('title', 'notes'))->toBe(['title' => 'Solstice', 'notes' => 'Bring a coat']);
});

it('offers and takes a button of a user who may write each of its fields', function () {
    $festival = festival(['minutes' => 30]);
    $press = fn (string $button) => patchJson("/festival/festivals/{$festival->id}?_button={$button}", ['title' => 'Midsummer', 'minutes' => 30]);

    expect(saveButtons("/festival/festivals/{$festival->id}/edit"))->toBe(['open_doors', 'overrun', 'postpone']);
    $press('sign')->assertForbidden();
    $press('settle')->assertForbidden();
    $press('unknown')->assertNotFound();
    expect($festival->refresh()->only('programme', 'minutes'))->toBe(['programme' => null, 'minutes' => 30]);

    switchTo(user('admin', 'admin@example.com'));
    expect(saveButtons("/festival/festivals/{$festival->id}/edit"))->toBe(['open_doors', 'overrun', 'sign', 'settle', 'postpone']);
    $press('sign')->assertRedirect();
    expect($festival->refresh()->programme)->toBe('Signed');
});

it('refuses a button that the form does not show', function () {
    switchTo(user('admin', 'admin@example.com'));
    $festival = festival(['minutes' => 30]);
    $press = fn (string $button, array $values) => patchJson("/festival/festivals/{$festival->id}?_button={$button}", ['title' => 'Midsummer', ...$values]);

    postJson('/festival/festivals?_button=postpone', ['title' => 'Midsummer', 'notes' => 'Rain'])->assertForbidden();
    $press('postpone', ['notes' => ''])->assertForbidden();
    $press('sign', ['minutes' => null])->assertForbidden();
    $press('postpone', ['notes' => 'Rain'])->assertRedirect();
    expect($festival->refresh()->minutes)->toBeNull();
});
