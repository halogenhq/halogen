<?php

declare(strict_types=1);

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Slider;
use Halogen\Form\TagsInput;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Tests\FestivalTestCase;
use Halogen\Tests\Fixtures\Festival\Band;
use Halogen\Tests\Fixtures\Festival\Festival;
use Halogen\Tests\Fixtures\Festival\Gig;
use Halogen\Tests\Fixtures\Festival\Hall;
use Illuminate\Support\Facades\DB;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;

uses(FestivalTestCase::class);

beforeEach(fn () => actingAs(user('admin')));

function guardedHall(): Hall
{
    return Hall::query()->create(['name' => 'Roundhouse', 'email' => 'desk@roundhouse.test', 'door_code' => '9041', 'is_guarded' => true]);
}

/**
 * @param  array<string, mixed>  $input
 * @param  array<string, string>  $headers
 * @return TestResponse<Response>
 */
function saveHall(Hall $hall, array $input, string $query = '', array $headers = []): TestResponse
{
    return patchJson("/festival/halls/{$hall->id}{$query}", $input, ['If-Match' => '*', ...$headers]);
}

it('keeps the value that the page shows its field without', function (string $query) {
    $hall = guardedHall();
    expect((array) data_get(wire(propsOf(get("/festival/halls/{$hall->id}/edit"), 'ResourcesEditProps')), 'record'))->not->toHaveKeys(['door_code', 'is_guarded']);

    saveHall($hall, ['name' => 'The Roundhouse', 'door_code' => '', 'is_guarded' => false], $query)->assertValid()->assertRedirect();
    expect($hall->refresh()->only('name', 'door_code', 'is_guarded'))->toBe(['name' => 'The Roundhouse', 'door_code' => '9041', 'is_guarded' => true]);
})->with(['the whole form' => '', 'a section' => '?_section=1']);

it('asks for no value that the record has, as the user types', function () {
    $check = ['Precognition' => 'true', 'Precognition-Validate-Only' => 'door_code'];
    saveHall(guardedHall(), ['door_code' => ''], headers: $check)->assertNoContent();

    $empty = Hall::query()->create(['name' => 'Cellar', 'email' => 'desk@cellar.test']);
    saveHall($empty, ['door_code' => ''], headers: $check)->assertUnprocessable();
});

it('writes the value that the user fills in', function () {
    $hall = guardedHall();
    saveHall($hall, ['name' => 'Roundhouse', 'door_code' => '7355', 'is_guarded' => true])->assertRedirect();

    expect($hall->refresh()->door_code)->toBe('7355');
});

it('keeps it in a layout over a related record', function () {
    $hall = guardedHall();
    $gig = Gig::query()->create(['title' => 'Opening night', 'hall_id' => $hall->id]);
    patchJson("/festival/gigs/{$gig->id}", [
        'title' => 'Closing night',
        'hall' => ['id' => $hall->id, 'name' => 'Roundhouse', 'email' => 'desk@roundhouse.test', 'door_code' => '', 'band_id' => null, 'plan' => null],
    ], ['If-Match' => '*'])->assertRedirect();

    expect($gig->refresh()->title)->toBe('Closing night')->and($hall->refresh()->door_code)->toBe('9041');
});

it('keeps it in the items of related records, at any depth, and in a join row', function (string $query) {
    $festival = Festival::query()->create(['title' => 'Winter', 'speakers' => [], 'sections' => [], 'contracts' => []]);
    $slot = $festival->slots()->create(['title' => 'Doors', 'pin' => '1234']);
    $cue = $slot->cues()->create(['name' => 'Lights', 'pin' => '5678']);
    $band = Band::query()->create(['name' => 'Ada']);
    $festival->bands()->attach($band, ['fee' => 100, 'pass' => 'AAA']);

    patchJson("/festival/festivals/{$festival->id}{$query}", [
        'title' => 'Winter',
        'slots' => [['id' => $slot->id, 'title' => 'Opening', 'minutes' => 30, 'pin' => '', 'cues' => [['name' => 'Sound'], ['id' => $cue->id, 'name' => 'Fog', 'pin' => '']]]],
        'bands' => [['id' => $band->id, 'fee' => 200, 'pass' => '']],
    ], ['If-Match' => '*'])->assertValid()->assertRedirect();

    expect($slot->refresh()->only('title', 'pin'))->toBe(['title' => 'Opening', 'pin' => '1234'])
        ->and($cue->refresh()->only('name', 'pin'))->toBe(['name' => 'Fog', 'pin' => '5678'])
        ->and(DB::table('band_festival')->get(['fee', 'pass'])->map(fn (object $row): array => (array) $row)->all())->toBe([['fee' => 200, 'pass' => 'AAA']]);
})->with(['the whole form' => '', 'a section' => '?_section=1']);

it('tells a field that is as empty as its page showed it', function () {
    /** @var Column<Hall, mixed> $column */
    $column = new Columns(Hall::class)->name;

    expect(TextInput::make($column)->isEmptyOnPage(''))->toBeTrue()
        ->and(TextInput::make($column)->isEmptyOnPage('0'))->toBeFalse()
        ->and(Toggle::make($column)->isEmptyOnPage(false))->toBeTrue()
        ->and(Toggle::make($column)->isEmptyOnPage(true))->toBeFalse()
        ->and(TagsInput::make($column)->isEmptyOnPage([]))->toBeTrue()
        ->and(Slider::make($column)->minValue(5)->isEmptyOnPage(5))->toBeTrue()
        ->and(Slider::make($column)->minValue(5)->isEmptyOnPage(6))->toBeFalse()
        ->and(Slider::range($column)->minValue(5)->maxValue(9)->isEmptyOnPage([5, 9]))->toBeTrue()
        ->and(Slider::range($column)->minValue(5)->maxValue(9)->isEmptyOnPage([5, 8]))->toBeFalse();
});
