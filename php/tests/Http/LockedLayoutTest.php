<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Grid;
use Halogen\Form\Group;
use Halogen\Form\Repeater;
use Halogen\Form\Section;
use Halogen\Form\Tab;
use Halogen\Form\Tabs;
use Halogen\Form\TextInput;
use Halogen\Tests\FestivalTestCase;
use Halogen\Tests\Fixtures\Festival\Festival;
use Halogen\Tests\Fixtures\Festival\FestivalResource;
use Halogen\Tests\Fixtures\Festival\Gig;
use Halogen\Tests\Fixtures\Festival\GigResource;
use Halogen\Tests\Fixtures\Festival\Hall;
use Halogen\Tests\Fixtures\Festival\Speaker;

use function Halogen\Form\field;
use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(FestivalTestCase::class);

beforeEach(fn () => actingAs(user('editor')));

/** @param Closure(Columns<Festival>): Form $form */
function lockedFestivals(Closure $form): void
{
    app()->instance(FestivalResource::class, new class($form) extends FestivalResource
    {
        /** @param Closure(Columns<Festival>): Form $festivalForm */
        public function __construct(private Closure $festivalForm) {}

        public function form(Columns $festival): Form
        {
            return ($this->festivalForm)($festival);
        }
    });
}

/** @return array<string, array<string, mixed>> */
function festivalFields(Festival $festival): array
{
    return shownFields(data_get(wire(propsOf(get("/festival/festivals/{$festival->id}/edit"), 'ResourcesEditProps')), 'resource.form.components'));
}

it('locks the fields of a layout for a user whom the policy refuses, and writes none of them', function () {
    lockedFestivals(fn (Columns $festival): Form => Form::make([
        TextInput::make($festival->title)->required(),
        Tabs::make([
            Tab::make('Money')->editableFor('negotiate')->schema([
                Grid::make()->schema([TextInput::make($festival->programme)]),
                Repeater::make($festival->speakers, Speaker::class, fn (Columns $speaker): array => [TextInput::make($speaker->name)]),
            ]),
        ]),
    ]));
    $festival = festival(['programme' => 'Agreed', 'speakers' => [['name' => 'Ada']]]);
    $save = fn () => patchJson("/festival/festivals/{$festival->id}", ['title' => 'Solstice', 'programme' => 'Mine', 'speakers' => [['name' => 'Eve']]])->assertRedirect();

    $fields = festivalFields($festival);
    expect($fields['title']['readOnly'] ?? false)->toBeFalse()
        ->and($fields['programme']['readOnly'] ?? false)->toBeTrue()
        ->and($fields['speakers']['readOnly'] ?? false)->toBeTrue();
    $save();
    expect($festival->refresh()->title)->toBe('Solstice')->and($festival->programme)->toBe('Agreed')
        ->and(data_get($festival->toArray(), 'speakers.0.name'))->toBe('Ada');

    switchTo(user('admin', 'admin@example.com'));
    expect(festivalFields($festival)['programme']['readOnly'] ?? false)->toBeFalse();
    $save();
    expect($festival->refresh()->programme)->toBe('Mine')->and(data_get($festival->toArray(), 'speakers.0.name'))->toBe('Eve');
});

it('asks for the ability of the layout and that of the field', function () {
    lockedFestivals(fn (Columns $festival): Form => Form::make([
        TextInput::make($festival->title)->required(),
        Section::make('Money')->editableFor('negotiate')->schema([TextInput::make($festival->programme)->editableFor('viewAny')]),
    ]));
    $festival = festival(['programme' => 'Agreed']);

    patchJson("/festival/festivals/{$festival->id}", ['title' => 'Solstice', 'programme' => 'Mine'])->assertRedirect();
    expect($festival->refresh()->programme)->toBe('Agreed');
});

it('disables the fields of a layout while its condition holds, beside their own', function () {
    lockedFestivals(fn (Columns $festival): Form => Form::make([
        TextInput::make($festival->title)->required(),
        TextInput::make($festival->minutes)->integer(),
        Section::make('Programme')->disabledWhen(field($festival->minutes)->gte(90))->schema([
            TextInput::make($festival->programme)->required(),
            TextInput::make($festival->notes)->disabledWhen(field($festival->title)->contains('Secret')),
        ]),
    ]));
    $festival = festival(['programme' => 'Agreed', 'notes' => 'Kept']);
    $save = fn (string $title, int $minutes) => patchJson("/festival/festivals/{$festival->id}", ['title' => $title, 'minutes' => $minutes, 'programme' => '', 'notes' => 'Mine']);

    $save('Solstice', 30)->assertOnlyJsonValidationErrors('programme');
    $save('Solstice', 90)->assertRedirect();
    expect($festival->refresh()->only('title', 'programme', 'notes'))->toBe(['title' => 'Solstice', 'programme' => 'Agreed', 'notes' => 'Kept']);
    expect(festivalFields($festival)['notes']['disabledWhen'] ?? null)->toMatchArray(['op' => 'or']);
});

it('writes no related record while its layout is disabled', function () {
    app()->instance(GigResource::class, new class extends GigResource
    {
        public function form(Columns $gig): Form
        {
            return Form::make([
                TextInput::make($gig->title)->required(),
                Group::belongsTo($gig->hall, fn (Columns $hall): array => [TextInput::make($hall->name)->required()])
                    ->disabledWhen(field($gig->title)->contains('Signed')),
            ]);
        }
    });
    $hall = Hall::query()->create(['name' => 'Roundhouse', 'email' => 'desk@roundhouse.test']);
    $gig = Gig::query()->create(['title' => 'Opening night', 'hall_id' => $hall->id]);
    $save = fn (string $title, string $name) => patchJson("/festival/gigs/{$gig->id}", ['title' => $title, 'hall' => ['id' => $hall->id, 'name' => $name]], ['If-Match' => '*'])->assertRedirect();

    $save('Signed', 'Fabric');
    expect($hall->refresh()->name)->toBe('Roundhouse')->and($gig->refresh()->title)->toBe('Signed');
    $save('Opening night', 'Fabric');
    expect($hall->refresh()->name)->toBe('Fabric');
});

it('sets no field of a locked layout from the hook of another', function () {
    lockedFestivals(fn (Columns $festival): Form => Form::make([
        TextInput::make($festival->title)->afterStateUpdated(fn ($state) => $state->set($festival->programme, 'Changed')->set($festival->notes, 'Changed')),
        TextInput::make($festival->notes),
        Section::make('Money')->editableFor('negotiate')->schema([TextInput::make($festival->programme)]),
    ]));
    $change = fn () => postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => 'title', 'state' => ['title' => 'Solstice']])->assertOk()->json('state');

    expect($change())->toBe(['notes' => 'Changed']);
    switchTo(user('admin', 'admin@example.com'));
    expect($change())->toHaveKey('programme', 'Changed');
});
