<?php

declare(strict_types=1);

use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Columns;
use Halogen\Events\RecordCreated;
use Halogen\Events\RecordUpdated;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\KeyValue;
use Halogen\Form\Radio;
use Halogen\Form\Repeater;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\FestivalTestCase;
use Halogen\Tests\Fixtures\Festival\Band;
use Halogen\Tests\Fixtures\Festival\Contract;
use Halogen\Tests\Fixtures\Festival\Cue;
use Halogen\Tests\Fixtures\Festival\Festival;
use Halogen\Tests\Fixtures\Festival\FestivalResource;
use Halogen\Tests\Fixtures\Festival\Slot;
use Halogen\Tests\Fixtures\Festival\Speaker;
use Halogen\Tests\Fixtures\Festival\Terms;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Facades\Storage;

use function Halogen\Form\field;
use function Halogen\Form\outerField;
use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;
use function Pest\Laravel\withoutExceptionHandling;

uses(FestivalTestCase::class);

beforeEach(fn () => actingAs(user('editor')));

/** @param array<string, mixed> $attributes */
function slot(Festival $festival, array $attributes = []): Slot
{
    return Slot::query()->create(['festival_id' => $festival->id, 'title' => 'Doors', ...$attributes])->refresh();
}

function copied(Festival $festival): Festival
{
    postJson("/festival/festivals/{$festival->id}/actions/replicate")->assertValid()->assertRedirect();

    return Festival::query()->latest('id')->firstOrFail();
}

it('compares the items of a change by the fields that the reader sees', function () {
    $festival = festival(['contracts' => [['party' => 'Ada', 'fee' => 900]]]);
    $changes = fn (): mixed => get("/festival/festivals/{$festival->id}", [
        'X-Inertia' => 'true', 'X-Inertia-Version' => version('festival'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/View', 'X-Inertia-Partial-Data' => 'activity',
    ])->assertOk()->json('props.activity.data.0.changes');

    switchTo(user('admin', 'chief@example.com'));
    patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'contracts' => [['party' => 'Ada', 'fee' => 950]]])->assertRedirect();
    expect($changes())->toHaveCount(1)
        ->and(data_get($changes(), '0.old'))->toBe([['party' => 'Ada', 'fee' => 900]])
        ->and(data_get($changes(), '0.new'))->toBe([['party' => 'Ada', 'fee' => 950]]);
    patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'contracts' => [['party' => 'Grace', 'fee' => 990]]])->assertRedirect();
    switchTo(user('editor', 'grace@example.com'));
    expect(data_get($changes(), '0.new'))->toBe([['party' => 'Grace']]);
    switchTo(user('admin', 'alan@example.com'));
    patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'contracts' => [['party' => 'Grace', 'fee' => 995]]])->assertRedirect();
    switchTo(user('editor', 'edsger@example.com'));
    expect($changes())->toBe([]);
});

describe('items in a column', function () {
    it('stores what the fields of each item take, and drops the rest', function () {
        postJson('/festival/festivals', [
            'title' => 'Midsummer',
            'speakers' => [['name' => ' Ada ', 'minutes' => '45', 'keynote' => true, 'email' => 'ada@example.com', 'admin' => true, 'photo_name' => 'forged.png'], ['name' => 'Grace']],
            'sections' => [['type' => 'heading', 'data' => ['content' => 'Friday', 'x' => 1], 'y' => 2]],
        ])->assertRedirect();

        $festival = Festival::query()->sole();
        expect($festival->speakers)->toEqual([['name' => 'Ada', 'minutes' => 45, 'keynote' => true, 'email' => 'ada@example.com'], ['name' => 'Grace']])
            ->and($festival->sections)->toEqual([['type' => 'heading', 'data' => ['content' => 'Friday']]]);
    });

    it('checks each item over its own values', function () {
        postJson('/festival/festivals', [
            'title' => 'Midsummer',
            'speakers' => [['name' => 'Ada', 'keynote' => true], ['name' => '', 'minutes' => 300, 'keynote' => false]],
            'sections' => [['type' => 'story', 'data' => ['title' => null]]],
        ])->assertJsonValidationErrors(['speakers.0.email', 'speakers.1.name', 'speakers.1.minutes', 'sections.0.data.title'])
            ->assertJsonMissingValidationErrors(['speakers.0.name', 'speakers.1.email', 'title']);
        expect(Festival::query()->count())->toBe(0);
    });

    it('answers a live validation of one field of an item', function () {
        $only = fn (string $paths): array => ['Precognition' => 'true', 'Precognition-Validate-Only' => $paths];
        $values = ['speakers' => [['name' => '', 'minutes' => 300]]];

        expect(array_keys((array) postJson('/festival/festivals', $values, $only('speakers.0.minutes'))->assertUnprocessable()->json('errors')))->toBe(['speakers.0.minutes']);
        postJson('/festival/festivals', $values, $only('speakers.0.topic'))->assertNoContent();
    });

    it('refuses what is no item of the list', function (mixed $speakers, string $error) {
        postJson('/festival/festivals', ['title' => 'Midsummer', 'speakers' => $speakers])->assertJsonValidationErrors($error);
    })->with([
        'a text' => ['Ada', 'speakers'],
        'an object' => [['a' => ['name' => 'Ada']], 'speakers'],
        'an item that is a text' => [['Ada'], 'speakers.0'],
        'an item that is a list' => [[['Ada']], 'speakers.0'],
    ]);

    it('refuses a block of a type that the builder lacks, and one type too often', function () {
        postJson('/festival/festivals', ['title' => 'Midsummer', 'sections' => [['type' => 'script', 'data' => []]]])->assertJsonValidationErrors('sections.0');
        $story = ['type' => 'story', 'data' => ['title' => 'One']];
        postJson('/festival/festivals', ['title' => 'Midsummer', 'sections' => [$story, $story]])->assertJsonValidationErrors('sections');
    });

    it('limits the items of a form, and refuses to read a list too long for it', function () {
        $many = fn (int $count): array => array_fill(0, $count, ['name' => 'Ada']);

        postJson('/festival/festivals', ['title' => 'Midsummer', 'speakers' => $many(5)])->assertJsonValidationErrors('speakers');
        postJson('/festival/festivals', ['title' => 'Midsummer', 'speakers' => $many(11)])->assertStatus(413);
    });

    it('takes a distinct value once among the items', function () {
        postJson('/festival/festivals', ['title' => 'Midsummer', 'speakers' => [
            ['name' => 'Ada', 'keynote' => true, 'email' => 'ada@example.com'], ['name' => 'Grace', 'keynote' => true, 'email' => 'ada@example.com'], ['name' => 'Joan', 'keynote' => false, 'email' => null], ['name' => 'Mary', 'keynote' => false, 'email' => ''],
        ]])->assertJsonValidationErrors(['speakers.1.keynote', 'speakers.1.email'])->assertJsonMissingValidationErrors(['speakers.0.keynote', 'speakers.0.email', 'speakers.2.email', 'speakers.3.keynote', 'speakers.3.email']);
    });

    it('keeps a list with a field that the user may not see as it is', function () {
        $festival = festival(['contracts' => [['party' => 'Ada', 'fee' => 90417355]]]);

        expect(edited($festival)['contracts'])->toBe([['party' => 'Ada']])
            ->and((string) get("/festival/festivals/{$festival->id}/edit")->getContent())->not->toContain('90417355');
        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'contracts' => [['party' => 'Mallory', 'fee' => 1]]]);
        expect($festival->refresh()->contracts)->toEqual([['party' => 'Ada', 'fee' => 90417355]]);

        switchTo(user('admin', 'admin@example.com'));
        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'contracts' => [['party' => 'Ada', 'fee' => 950]]])->assertRedirect();
        expect($festival->refresh()->contracts)->toEqual([['party' => 'Ada', 'fee' => 950]]);
    });

    it('keeps a number and its text apart in the pairs of two items', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                return Form::make([
                    TextInput::make($festival->title)->required(),
                    Repeater::make($festival->contracts, Terms::class, fn (Columns $terms): array => [TextInput::make($terms->party), KeyValue::make($terms->details)]),
                ]);
            }
        });
        $contracts = [['party' => 'Ada', 'details' => ['fee' => 950, 'floor' => 2]], ['party' => 'Grace', 'details' => ['fee' => '950']]];
        $festival = festival(['contracts' => $contracts]);

        patchJson("/festival/festivals/{$festival->id}", ['title' => 'Autumn', 'contracts' => $contracts])->assertValid()->assertRedirect();
        expect($festival->refresh()->contracts)->toBe($contracts);

        $contracts[0]['details'] = ['fee' => '900', 'floor' => '2'];
        patchJson("/festival/festivals/{$festival->id}", ['title' => 'Autumn', 'contracts' => $contracts])->assertValid()->assertRedirect();
        expect(data_get($festival->refresh()->contracts, '0.details'))->toBe(['fee' => '900', 'floor' => 2]);
    });

    it('searches the select of an item that finds its options, of two on one column', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                return Form::make([
                    TextInput::make($festival->title)->required(),
                    Repeater::make($festival->speakers, Speaker::class, fn (Columns $speaker): array => [
                        TextInput::make($speaker->name)->required(),
                        Select::make($speaker->topic)->options(['iron' => 'Iron'])->hiddenOn(Operation::Edit),
                        Select::make($speaker->topic)->searchResultsUsing(fn (string $search): array => ['steel' => 'Steel'])->optionLabelsUsing(fn (array $topics): array => ['steel' => 'Steel'])->hiddenOn(Operation::Create),
                    ]),
                ]);
            }
        });
        $festival = festival();

        foreach (['', "?record={$festival->id}"] as $page) {
            expect(getJson("/festival/festivals/fields/speakers.topic/options{$page}")->assertOk()->json('*.value'))->toBe(['steel']);
        }
        $speaks = fn (string $topic): array => ['title' => 'Midsummer', 'speakers' => [['name' => 'Ada', 'topic' => $topic]]];
        postJson('/festival/festivals', $speaks('steel'))->assertJsonValidationErrors('speakers.0.topic');
        postJson('/festival/festivals', $speaks('iron'))->assertRedirect();
        patchJson("/festival/festivals/{$festival->id}", $speaks('iron'))->assertJsonValidationErrors('speakers.0.topic');
        patchJson("/festival/festivals/{$festival->id}", $speaks('steel'))->assertRedirect();
    });

    it('shows the options of another field as buttons, and takes no other', function (bool $asRadio) {
        app()->instance(FestivalResource::class, new class($asRadio) extends FestivalResource
        {
            public function __construct(private readonly bool $asRadio) {}

            public function form(Columns $festival): Form
            {
                $acts = fn (string $programme): array => $programme === 'folk' ? ['fiddle' => 'Fiddle', 'harp' => 'Harp'] : [];

                return Form::make([
                    TextInput::make($festival->title)->required(),
                    TextInput::make($festival->programme)->nullable(),
                    ($this->asRadio ? Radio::make($festival->notes) : ToggleButtons::make($festival->notes))->nullable()->optionsUsing($acts, $festival->programme),
                    CheckboxList::make($festival->speakers)->optionsUsing($acts, $festival->programme),
                ]);
            }
        });
        foreach (['notes', 'speakers'] as $name) {
            expect(getJson("/festival/festivals/fields/{$name}/options?parent=folk")->assertOk()->json('*.value'))->toBe(['fiddle', 'harp'])
                ->and(getJson("/festival/festivals/fields/{$name}/options?parent=")->assertOk()->json())->toBe([]);
        }

        $sent = ['title' => 'Midsummer', 'programme' => 'folk', 'notes' => 'harp', 'speakers' => ['harp', 'fiddle']];
        postJson('/festival/festivals', ['programme' => 'rock'] + $sent)->assertJsonValidationErrors(['notes', 'speakers']);
        postJson('/festival/festivals', ['speakers' => ['harp', 'drums']] + $sent)->assertOnlyJsonValidationErrors(['speakers']);
        postJson('/festival/festivals', $sent)->assertValid()->assertRedirect();
        $festival = Festival::query()->latest('id')->firstOrFail();
        expect($festival->notes)->toBe('harp')->and($festival->speakers)->toBe(['harp', 'fiddle']);
        patchJson("/festival/festivals/{$festival->id}", ['programme' => 'rock'])->assertJsonValidationErrors(['notes', 'speakers']);
    })->with(['a radio' => true, 'toggle buttons' => false]);

    it('labels the choices that an item which the user adds starts with', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                $topics = fn (Select $topic): Select => $topic->searchResultsUsing(fn (string $search): array => ['steel' => 'Steel', 'iron' => 'Iron'])
                    ->optionLabelsUsing(fn (array $topics): array => array_intersect_key(['steel' => 'Steel', 'iron' => 'Iron'], array_flip($topics)));

                return Form::make([
                    TextInput::make($festival->title)->required(),
                    Repeater::make($festival->speakers, Speaker::class, fn (Columns $speaker): array => [
                        TextInput::make($speaker->name)->required(),
                        $topics(Select::make($speaker->topic))->defaultUsing(fn (): string => 'steel'),
                        $topics(Select::make($speaker->email))->default('iron')->hiddenOn(Operation::Edit),
                    ]),
                    Repeater::hasMany($festival->slots, fn (Columns $slot): array => [
                        TextInput::make($slot->title),
                        Repeater::hasMany($slot->cues, fn (Columns $cue): array => [$topics(Select::make($cue->name))->default('iron')]),
                    ]),
                ]);
            }
        });
        $festival = festival(['speakers' => [['name' => 'Ada', 'topic' => 'iron']]]);
        [$iron, $steel] = [['label' => 'Iron', 'value' => 'iron'], ['label' => 'Steel', 'value' => 'steel']];

        expect((array) json_decode((string) json_encode(data_get(propsOf(get('/festival/festivals/create'), 'ResourcesCreateProps'), 'optionLabels')), associative: true))
            ->toEqual(['speakers.topic' => [$steel], 'speakers.email' => [$iron], 'slots.cues.name' => [$iron]])
            ->and(edited($festival, 'optionLabels'))->toEqual(['speakers.topic' => [$iron, $steel], 'slots.cues.name' => [$iron]]);
    });

    it('reads the form around an item in its options and its conditions', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                return Form::make([
                    TextInput::make($festival->title)->required(),
                    TextInput::make($festival->minutes)->integer()->disabledWhen(field($festival->title)->eq('Closed')),
                    Repeater::make($festival->speakers, Speaker::class, fn (Columns $speaker): array => [
                        TextInput::make($speaker->name)->afterStateUpdated(fn (FormState $state): FormState => $state->set($speaker->email, $state->get($speaker->topic))),
                        Select::make($speaker->topic)->nullable()->optionsUsing(fn (string $title, string $name): array => ["{$title} {$name}" => 'Talk'], outerField($festival->title), $speaker->name),
                        TextInput::make($speaker->email)->nullable()->requiredWhen(outerField($festival->minutes)->gt(60)),
                    ]),
                    Repeater::hasMany($festival->slots, fn (Columns $slot): array => [
                        TextInput::make($slot->title),
                        Repeater::hasMany($slot->cues, fn (Columns $cue): array => [
                            TextInput::make($cue->name)->requiredWhen(outerField($festival->title)->outer()->eq('Midsummer')->and(outerField($slot->title)->eq('Finale'))),
                        ]),
                    ]),
                ]);
            }
        });
        $festival = festival(['speakers' => [['name' => 'Ada', 'topic' => 'gone']]]);
        $speaks = fn (string $topic, mixed ...$beside): array => ['title' => 'Midsummer', 'speakers' => [['name' => 'Ada', 'topic' => $topic]], ...$beside];

        postJson('/festival/festivals', $speaks('Midwinter Ada'))->assertJsonValidationErrors('speakers.0.topic');
        postJson('/festival/festivals', $speaks('Midsummer Ada', minutes: 90))->assertJsonValidationErrors('speakers.0.email');
        postJson('/festival/festivals', $speaks('Closed Ada', title: 'Closed', minutes: 90))->assertRedirect();
        postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => 'speakers.0.name', 'state' => $speaks('Midsummer Ada')])
            ->assertExactJson(['state' => ['speakers.0.email' => 'Midsummer Ada']]);

        patchJson("/festival/festivals/{$festival->id}", $speaks('gone'))->assertRedirect();
        patchJson("/festival/festivals/{$festival->id}", $speaks('gone', title: 'Midwinter'))->assertJsonValidationErrors('speakers.0.topic');
        patchJson("/festival/festivals/{$festival->id}", ['title' => 'Midwinter'])->assertJsonValidationErrors('speakers.0.topic');
        patchJson("/festival/festivals/{$festival->id}", ['title' => 'Midsummer', 'minutes' => 30])->assertRedirect();

        $slots = [['title' => 'Doors', 'cues' => [['name' => '']]], ['title' => 'Finale', 'cues' => [['name' => '']]]];
        expect(postJson('/festival/festivals', ['title' => 'Midsummer', 'slots' => $slots])->json('errors'))->toHaveKeys(['slots.1.cues.0.name'])->toHaveCount(1);
    });

    it('offers and takes the records that the user lists alone', function () {
        [$open, $secret] = [Band::query()->create(['name' => 'Open']), Band::query()->create(['name' => 'Hidden', 'secret' => true])];
        $story = fn (int|string $band): array => ['title' => 'Midsummer', 'sections' => [['type' => 'story', 'data' => ['title' => 'One', 'band_id' => $band]]]];

        expect(getJson('/festival/festivals/fields/sections.story.band_id/options')->assertOk()->json('*.label'))->toBe(['Open']);
        getJson('/festival/festivals/fields/sections.heading.band_id/options')->assertNotFound();
        postJson('/festival/festivals', $story($secret->id))->assertJsonValidationErrors('sections.0.data.band_id');
        postJson('/festival/festivals', $story((string) $open->id))->assertRedirect();
        $festival = Festival::query()->sole();
        expect($festival->sections[0]['data']['band_id'])->toBe($open->id)
            ->and(edited($festival, 'optionLabels'))->toEqual(['sections.story.band_id' => [['value' => (string) $open->id, 'label' => 'Open']]]);
    });
});

describe('a live field of an item', function () {
    it('sets the values of its own item', function () {
        $state = ['title' => 'Midsummer', 'speakers' => [['name' => 'Ada', 'topic' => 'Kept'], ['name' => 'Grace', 'topic' => null]]];

        postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => 'speakers.1.name', 'state' => $state])->assertOk()
            ->assertExactJson(['state' => ['speakers.1.topic' => "Grace's talk"]]);
        postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => 'speakers.2.name', 'state' => $state])->assertNotFound();
        postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => 'speakers.name', 'state' => $state])->assertNotFound();
        postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => 'speakers.1.topic', 'state' => $state])->assertNotFound();
    });

    it('comes before the hook of its list, which reads the items and sets a read-only total', function () {
        $state = ['title' => 'Midsummer', 'minutes' => 999, 'slots' => [['title' => 'Doors', 'minutes' => '45'], ['title' => 'Late', 'minutes' => 'soon'], ['title' => 'Encore', 'minutes' => null]]];
        $change = fn (string $field) => postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => $field, 'state' => $state])->assertOk();

        $change('slots')->assertExactJson(['state' => ['minutes' => 45]]);
        $change('slots.2.title')->assertExactJson(['state' => ['slots.2.minutes' => 6, 'minutes' => 51]]);
        postJson('/festival/festivals', $state)->assertJsonValidationErrors('slots.1.minutes');
        $state['slots'] = [['title' => 'Doors', 'minutes' => 45]];
        postJson('/festival/festivals', $state)->assertRedirect();
        expect(Festival::query()->sole()->minutes)->toBeNull();
    });

    it('reads and sets the fields of its own item alone', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                return Form::make([
                    TextInput::make($festival->title),
                    Repeater::make($festival->speakers, Speaker::class, fn (Columns $speaker): array => [
                        TextInput::make($speaker->name)->afterStateUpdated(fn (FormState $state): FormState => $state->set($festival->title, 'Taken')),
                    ]),
                ]);
            }
        });

        withoutExceptionHandling();
        expect(fn () => postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => 'speakers.0.name', 'state' => ['speakers' => [['name' => 'Ada']]]]))
            ->toThrow(LogicException::class, "[title] is a column of Festival, and this hook has the fields of Speaker alone. A repeater's own afterStateUpdated() has the form around its items.");
    });

    it('sets the items of each kind of list from the hook of another field, by what the user may set', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                return Form::make([
                    TextInput::make($festival->title)->afterStateUpdated(fn (FormState $state): FormState => $state
                        ->eachItemIn($festival->speakers, Speaker::class, fn (FormState $line, Columns $speaker): FormState => $line->set($speaker->topic, "{$line->get($speaker->name)} at {$state->get($festival->title)}")->set($speaker->minutes, 5)->setHidden($speaker->email, true))
                        ->eachItem($festival->slots, fn (FormState $line, Columns $slot): FormState => $line->set($slot->minutes, 10)->set($slot->room, 'Main')
                            ->eachItem($slot->cues, fn (FormState $inner, Columns $cue): FormState => $inner->set($cue->name, 'Lights')))
                        ->eachItemIn($festival->contracts, Contract::class, fn (FormState $line, Columns $contract): FormState => $line->set($contract->party, 'Changed'))
                        ->set($festival->minutes, $state->items($festival->slots)->sum(fn (Slot $slot): int => $slot->minutes))),
                    Repeater::make($festival->speakers, Speaker::class, fn (Columns $speaker): array => [
                        TextInput::make($speaker->name),
                        TextInput::make($speaker->topic),
                        TextInput::make($speaker->minutes)->hiddenOn(Operation::Create),
                        TextInput::make($speaker->email),
                    ]),
                    Repeater::hasMany($festival->slots, fn (Columns $slot): array => [
                        TextInput::make($slot->title),
                        TextInput::make($slot->minutes),
                        TextInput::make($slot->room)->editableFor('assignRoom'),
                        Repeater::hasMany($slot->cues, fn (Columns $cue): array => [TextInput::make($cue->name)]),
                    ]),
                    Repeater::make($festival->contracts, Contract::class, fn (Columns $contract): array => [TextInput::make($contract->party)])->disabled(),
                    TextInput::make($festival->minutes)->readOnly(),
                ]);
            }
        });
        $state = [
            'title' => 'Midsummer', 'speakers' => [['name' => 'Ada'], ['name' => 'Grace']], 'contracts' => [['party' => 'Ada']],
            'slots' => [['title' => 'Doors', 'minutes' => 45, 'cues' => [['name' => 'Sound']]]],
        ];
        $change = fn () => postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => 'title', 'state' => $state])->assertOk();
        $set = [
            'speakers.0.topic' => 'Ada at Midsummer', 'speakers.1.topic' => 'Grace at Midsummer', 'slots.0.minutes' => 10, 'slots.0.cues.0.name' => 'Lights', 'minutes' => 10,
        ];

        expect($change()->json())->toEqual(['state' => $set, 'fields' => ['speakers.0.email' => ['hidden' => true], 'speakers.1.email' => ['hidden' => true]]]);
        switchTo(user('admin', 'admin@example.com'));
        expect($change()->json('state'))->toEqual([...$set, 'slots.0.room' => 'Main']);
    });

    it('adds items up to the most of their list and removes some, which takes along what the hooks set in them', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                $tidy = function (FormState $state) use ($festival): void {
                    $state->removeItems($festival->slots, fn (FormState $line, Columns $slot): bool => $line->get($slot->title) === null);
                    foreach (explode(',', (string) $state->get($festival->title)) as $title) {
                        $isAdded = $state->addItem($festival->slots, function (FormState $line, Columns $slot) use ($title): void {
                            $line->set($slot->title, trim($title))->setRequired($slot->room, true);
                            $line->addItem($slot->cues, fn (FormState $inner, Columns $cue): FormState => $inner->setHidden($cue->name, $inner->get($cue->name) === 'Sound'));
                        });
                        if (! $isAdded) {
                            break;
                        }
                    }
                    $state->addItemIn($festival->contracts, Contract::class);
                    $state->removeItemsIn($festival->contracts, Contract::class, fn (): bool => true);
                    $state->set($festival->minutes, $state->items($festival->slots)->sum(fn (Slot $slot): int => $slot->minutes));
                };

                return Form::make([
                    TextInput::make($festival->title)->afterStateUpdated($tidy),
                    Repeater::hasMany($festival->slots, fn (Columns $slot): array => [
                        TextInput::make($slot->title)->afterStateUpdated(fn (FormState $state): FormState => $state->set($slot->minutes, 6)),
                        TextInput::make($slot->minutes)->integer()->default(5),
                        TextInput::make($slot->room)->visibleFor('assignRoom'),
                        Repeater::hasMany($slot->cues, fn (Columns $cue): array => [TextInput::make($cue->name)->default('Sound')])->defaultItems(1),
                    ])->maxItems(3)->afterStateUpdated($tidy),
                    Repeater::make($festival->contracts, Contract::class, fn (Columns $contract): array => [TextInput::make($contract->party)])->disabled(),
                    TextInput::make($festival->minutes)->readOnly(),
                ]);
            }
        });
        $state = ['title' => 'Doors, Encore, Late', 'slots' => [['title' => ''], ['title' => 'Talk', 'minutes' => 45]], 'contracts' => [['party' => 'Ada']]];
        $change = fn (string $field, array $state) => postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => $field, 'state' => $state])->assertOk();

        expect($change('title', $state)->json())->toEqual([
            'items' => ['slots' => [1, null, null], 'slots.1.cues' => [0, null], 'slots.2.cues' => [0, null]],
            'state' => ['slots.1.title' => 'Doors', 'slots.2.title' => 'Encore', 'minutes' => 55],
            'fields' => ['slots.1.cues.1.name' => ['hidden' => true], 'slots.2.cues.1.name' => ['hidden' => true]],
        ]);
        $state['title'] = 'Doors';
        expect($change('slots.1.title', $state)->json())->toEqual([
            'items' => ['slots' => [1, null], 'slots.1.cues' => [0, null]],
            'state' => ['slots.0.minutes' => 6, 'slots.1.title' => 'Doors', 'minutes' => 11],
            'fields' => ['slots.1.cues.1.name' => ['hidden' => true]],
        ]);
        expect($change('slots.0.title', $state)->json('state'))->toEqual(['slots.1.title' => 'Doors', 'minutes' => 50]);
    });

    it('sends a list whole that a hook sets whole and then adds to', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                return Form::make([
                    TextInput::make($festival->title)->afterStateUpdated(function (FormState $state) use ($festival): void {
                        $state->set($festival->contracts, [new Contract('Ada', 40), new Contract('Grace', 50)]);
                        $state->removeItemsIn($festival->contracts, Contract::class, fn (FormState $line, Columns $contract): bool => $line->get($contract->party) === 'Ada');
                        $state->addItemIn($festival->contracts, Contract::class, fn (FormState $line, Columns $contract): FormState => $line->set($contract->party, 'Linus')->setDisabled($contract->fee, true));
                    }),
                    Repeater::make($festival->contracts, Contract::class, fn (Columns $contract): array => [
                        TextInput::make($contract->party),
                        TextInput::make($contract->fee)->integer()->default(60),
                    ]),
                ]);
            }
        });

        postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => 'title', 'state' => ['title' => 'Midsummer', 'contracts' => [['party' => 'Niklaus']]]])
            ->assertOk()->assertExactJson([
                'state' => ['contracts' => [['party' => 'Grace', 'fee' => 50], ['party' => 'Linus', 'fee' => 60]]],
                'fields' => ['contracts.1.fee' => ['disabled' => true]],
            ]);
    });

    it('refuses a class that the items of a column are not of', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                return Form::make([
                    TextInput::make($festival->title)->afterStateUpdated(fn (FormState $state): FormState => $state->eachItemIn($festival->speakers, Contract::class, fn (FormState $line, Columns $contract): FormState => $line->set($contract->party, 'Ada'))),
                    Repeater::make($festival->speakers, Speaker::class, fn (Columns $speaker): array => [TextInput::make($speaker->name)]),
                ]);
            }
        });

        withoutExceptionHandling();
        expect(fn () => postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => 'title', 'state' => ['title' => 'A', 'speakers' => [['name' => 'Ada']]]]))
            ->toThrow(LogicException::class, 'The items of [speakers] are of Speaker, not Contract.');
    });

    it('answers nothing of a field that the user may not see, in an item or beside it', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                return Form::make([
                    TextInput::make($festival->title)->required()->afterStateUpdated(fn (FormState $state): FormState => $state
                        ->set($festival->minutes, 90417355)->setHidden($festival->minutes, false)
                        ->set($festival->contracts, [new Contract('Ada', 90417355)])),
                    TextInput::make($festival->minutes)->integer()->readOnly()->visibleFor('negotiate'),
                    Repeater::make($festival->contracts, Contract::class, fn (Columns $contract): array => [
                        TextInput::make($contract->party)->required(),
                        TextInput::make($contract->fee)->integer()->visibleFor('negotiate'),
                    ]),
                    Repeater::hasMany($festival->slots, fn (Columns $slot): array => [
                        TextInput::make($slot->title)->afterStateUpdated(fn (FormState $state): FormState => $state
                            ->set($slot->minutes, 45)->set($slot->room, 'Vault')->setRequired($slot->room, true)),
                        TextInput::make($slot->minutes)->integer(),
                        TextInput::make($slot->room)->visibleFor('assignRoom'),
                    ]),
                ]);
            }
        });
        $change = fn (string $field) => postJson('/festival/festivals/form-state', ['action' => 'create', 'field' => $field, 'state' => ['title' => 'Midsummer', 'slots' => [['title' => 'Doors']]]])->assertOk();

        $change('slots.0.title')->assertExactJson(['state' => ['slots.0.minutes' => 45]]);
        expect((string) $change('title')->getContent())->not->toMatch('/90417355|minutes|fee/');
    });

    it('works in the modal of an action', function () {
        $festival = festival();

        postJson("/festival/festivals/{$festival->id}/actions/announce/form-state", ['field' => 'lineup.0.name', 'state' => ['lineup' => [['name' => 'Ada']]]])
            ->assertOk()->assertExactJson(['state' => ['lineup.0.topic' => "Ada's talk"]]);
    });
});

describe('a file of an item', function () {
    it('takes an upload to the item\'s own field', function () {
        $token = waiting('speakers.photo', png(), 'Ada.png');
        postJson('/festival/festivals', ['title' => 'Midsummer', 'speakers' => [['name' => 'Ada', 'photo' => $token]]])->assertRedirect();

        $speaker = Festival::query()->sole()->speakers[0];
        expect($speaker['photo'])->toMatch('#^speakers/[A-Za-z0-9]{40}\.png$#')->and($speaker['photo_name'])->toBe('Ada.png');
        assert(is_string($speaker['photo']));
        Storage::disk('local')->assertExists($speaker['photo']);
        expect(array_keys(edited(Festival::query()->sole(), 'fileUrls')))->toBe(['speakers.photo']);
    });

    it('takes no path that the list does not hold, and no upload of another field', function (Closure $file) {
        $festival = festival(['speakers' => [['name' => 'Ada', 'photo' => kept('speakers', 'a', 'png')]]]);
        slot($festival, ['poster' => kept('posters', 'b', 'png')]);
        festival(['speakers' => [['name' => 'Grace', 'photo' => kept('speakers', 'c', 'png')]]]);

        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'speakers' => [['name' => 'Ada', 'photo' => $file()]]])->assertJsonValidationErrors('speakers.0.photo');
        expect($festival->refresh()->speakers[0]['photo'])->toBe(kept('speakers', 'a', 'png'));
    })->with([
        'another record\'s' => [fn (): string => kept('speakers', 'c', 'png')],
        'another field\'s' => [fn (): string => kept('posters', 'b', 'png')],
        'one outside the disk' => [fn (): string => '../.env'],
        'another field\'s upload' => [fn (): string => waiting('slots.poster', png())],
    ]);

    it('moves with its item, and goes once no item holds it', function () {
        [$ada, $grace] = [kept('speakers', 'a', 'png'), kept('speakers', 'b', 'png')];
        Storage::disk('local')->put($ada, png());
        Storage::disk('local')->put($grace, png());
        $festival = festival(['speakers' => [['name' => 'Ada', 'photo' => $ada, 'photo_name' => 'Ada.png'], ['name' => 'Grace', 'photo' => $grace, 'photo_name' => 'Grace.png']]]);

        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'speakers' => [['name' => 'Grace', 'photo' => $grace], ['name' => 'Ada', 'photo' => $ada]]])->assertRedirect();
        expect($festival->refresh()->speakers)->toBe([['name' => 'Grace', 'photo' => $grace, 'photo_name' => 'Grace.png'], ['name' => 'Ada', 'photo' => $ada, 'photo_name' => 'Ada.png']]);

        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'speakers' => [['name' => 'Grace', 'photo' => $grace]]])->assertRedirect();
        Storage::disk('local')->assertMissing($ada)->assertExists($grace);

        postJson("/festival/festivals/{$festival->id}/actions/delete")->assertRedirect();
        Storage::disk('local')->assertMissing($grace);
    });

    it('goes to an action whose modal has a list', function () {
        $festival = festival();
        $token = waiting('lineup.photo', png(), 'Ada.png', '&action=announce&record='.$festival->id);

        postJson("/festival/festivals/{$festival->id}/actions/announce", ['lineup' => [['name' => 'Ada', 'photo' => waiting('speakers.photo', png())]]])->assertJsonValidationErrors('lineup.0.photo');
        postJson("/festival/festivals/{$festival->id}/actions/announce", ['lineup' => [['name' => 'Ada', 'photo' => $token]]])->assertRedirect();
        expect($festival->refresh()->speakers[0]['photo'])->toMatch('#^speakers/[A-Za-z0-9]{40}\.png$#');
    });

    it('stays with the record that a copy is of', function () {
        $path = kept('speakers', 'a', 'png');
        Storage::disk('local')->put($path, png());
        $festival = festival(['speakers' => [['name' => 'Ada', 'photo' => $path]]]);
        slot($festival);

        postJson("/festival/festivals/{$festival->id}/actions/replicate")->assertRedirect();
        $copy = Festival::query()->whereKeyNot($festival->id)->sole();
        expect($copy->speakers)->toBe([['name' => 'Ada', 'photo' => null, 'photo_name' => null]])->and($copy->slots()->count())->toBe(0);
    });
});

describe('items of related records', function () {
    it('creates, changes and deletes them with the record, in the form\'s order', function () {
        $festival = festival();
        [$doors, $band] = [slot($festival, ['position' => 1]), slot($festival, ['title' => 'Band', 'position' => 2])];

        expect(array_column((array) edited($festival)['slots'], 'title', 'id'))->toBe([$doors->id => 'Doors', $band->id => 'Band']);
        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => [['id' => $band->id, 'title' => 'The band', 'minutes' => 60], ['title' => 'Encore', 'minutes' => 10, 'cues' => [['name' => 'Lights']]]]])->assertRedirect();

        expect($festival->slots()->orderBy('position')->get(['title', 'minutes', 'position'])->toArray())->toBe([
            ['title' => 'The band', 'minutes' => 60, 'position' => 1], ['title' => 'Encore', 'minutes' => 10, 'position' => 2],
        ])->and(FestivalResource::$log)->toBe(['deleting Doors', 'deleted Doors', 'saved The band', 'created Encore'])
            ->and(Cue::query()->sole()->slot_id)->toBe($festival->slots()->where('title', 'Encore')->sole()->id);
    });

    it('tells a listener no password of an item', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                return Form::make([
                    TextInput::make($festival->title)->required(),
                    Repeater::hasMany($festival->slots, fn (Columns $slot): array => [
                        TextInput::make($slot->title)->required(),
                        TextInput::make($slot->room)->label('Door code')->password(),
                        Repeater::hasMany($slot->cues, fn (Columns $cue): array => [TextInput::make($cue->name)->password()]),
                    ]),
                ]);
            }
        });
        Event::fake([RecordCreated::class, RecordUpdated::class]);
        $slots = [['title' => 'Doors', 'room' => 'tulip-7', 'cues' => [['name' => 'orchid-9']]]];

        postJson('/festival/festivals', ['title' => 'Midsummer', 'slots' => $slots])->assertRedirect();
        $festival = Festival::query()->sole();
        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => [...$slots, ['title' => 'Encore', 'room' => 'tulip-8', 'cues' => []]]])->assertRedirect();

        expect($festival->slots()->pluck('room')->all())->toBe(['tulip-7', 'tulip-8']);
        $told = [...Event::dispatched(RecordCreated::class)->flatten(), ...Event::dispatched(RecordUpdated::class)->flatten()];
        expect($told)->toHaveCount(2);
        foreach ($told as $event) {
            expect(array_map(fn (mixed $item): mixed => data_get($item, 'title'), (array) data_get($event, 'changes.slots')))->toContain('Doors')
                ->and(preg_match('/tulip|orchid|room/', (string) json_encode($event)))->toBe(0);
        }
    });

    it('writes none of another record\'s under its key', function () {
        [$festival, $other] = [festival(), festival(['title' => 'Winter'])];
        $foreign = slot($other, ['title' => 'Theirs']);

        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => [['id' => $foreign->id, 'title' => 'Taken', 'festival_id' => $festival->id]]])->assertRedirect();

        expect($foreign->refresh()->only('title', 'festival_id'))->toBe(['title' => 'Theirs', 'festival_id' => $other->id])
            ->and($festival->slots()->pluck('title')->all())->toBe(['Taken'])
            ->and($festival->slots()->sole()->id)->not->toBe($foreign->id);
    });

    it('writes one record once for two items with its key', function () {
        $festival = festival();
        $slot = slot($festival);

        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => [['id' => $slot->id, 'title' => 'One'], ['id' => $slot->id, 'title' => 'Two']]])->assertRedirect();
        expect($festival->slots()->orderBy('position')->pluck('title')->all())->toBe(['One', 'Two'])->and($slot->refresh()->title)->toBe('One');
    });

    it('takes a value of an item that the same save deletes', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function form(Columns $festival): Form
            {
                return Form::make([
                    TextInput::make($festival->title)->required(),
                    Repeater::hasMany($festival->slots, fn (Columns $slot): array => [
                        TextInput::make($slot->title)->unique(),
                        Repeater::hasMany($slot->cues, fn (Columns $cue): array => [TextInput::make($cue->name)->unique()]),
                    ]),
                ]);
            }
        });
        $festival = festival();
        [$doors, $finale] = [slot($festival), slot($festival, ['title' => 'Finale', 'position' => 2])];
        $doors->cues()->create(['name' => 'Lights']);
        $save = fn (array $slots) => patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => $slots]);

        $save([['id' => $doors->id, 'title' => 'Doors'], ['id' => $finale->id, 'title' => 'Finale'], ['title' => 'Doors']])->assertJsonValidationErrors('slots.2.title');
        $save([['id' => $finale->id, 'title' => 'Finale'], ['title' => 'Doors', 'cues' => [['name' => 'Lights']]]])->assertRedirect();

        expect(Slot::query()->whereKey($doors->id)->exists())->toBeFalse()
            ->and($festival->slots()->orderBy('id')->pluck('title')->all())->toBe(['Finale', 'Doors'])
            ->and($festival->slots()->where('title', 'Doors')->sole()->cues()->pluck('name')->all())->toBe(['Lights']);
    });

    it('leaves one that the user does not list where it is', function () {
        $festival = festival();
        $secret = slot($festival, ['title' => 'Surprise', 'secret' => true]);

        expect((string) get("/festival/festivals/{$festival->id}/edit")->getContent())->not->toContain('Surprise');
        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => [['id' => $secret->id, 'title' => 'Seen']]])->assertRedirect();
        expect($secret->refresh()->title)->toBe('Surprise')->and($festival->slots()->count())->toBe(2);
    });

    it('asks the policy of the related record for each write, and undoes all of a refused one', function () {
        $festival = festival();
        [$free, $confirmed] = [slot($festival), slot($festival, ['title' => 'Headline', 'confirmed' => true, 'position' => 1])];

        patchJson("/festival/festivals/{$festival->id}", ['title' => 'Changed', 'slots' => [['title' => 'New']]])->assertForbidden();
        expect($festival->refresh()->title)->toBe('Midsummer')->and($festival->slots()->pluck('id')->all())->toBe([$free->id, $confirmed->id]);

        switchTo(user('proofreader', 'reader@example.com'));
        $as = fn (array $slots) => patchJson("/festival/festivals/{$festival->id}", ['title' => 'Changed', 'slots' => $slots]);
        $free->update(['position' => 1]);
        $confirmed->update(['position' => 2]);
        [$first, $second] = [['id' => $free->id, 'title' => 'Doors'], ['id' => $confirmed->id, 'title' => 'Headline']];
        $as([$first, ['id' => $confirmed->id, 'title' => 'Later']])->assertForbidden();
        $as([$first, $second, ['title' => 'New']])->assertForbidden();
        $as([$first, $second])->assertRedirect();
        expect($festival->refresh()->title)->toBe('Changed');
    });

    it('asks to create the items as often for twenty as for two', function (int $count) {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function table(Columns $festival): Table
            {
                return Table::make([TextColumn::make($festival->title)])->recordActions([ReplicateAction::make()->copiedItems([$festival->slots])]);
            }
        });
        $festival = festival();
        [$asked, $level] = [0, DB::transactionLevel()];
        // The write asks inside its transaction, and the page outside one.
        Gate::after(function (User $user, string $ability, mixed $answer, array $about) use (&$asked, $level): void {
            $asked += $ability === 'create' && $about === [Slot::class] && DB::transactionLevel() > $level ? 1 : 0;
        });

        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => array_map(fn (int $at): array => ['title' => "Slot {$at}"], range(1, $count))])->assertRedirect();
        expect($festival->slots()->count())->toBe($count)->and($asked)->toBe(1);
        $asked = 0;
        // Before the write, a copy asks whether it brings them.
        expect(copied($festival)->slots()->count())->toBe($count)->and($asked)->toBe(2);
    })->with([2, 20]);

    it('writes no field of an item that the user may not', function () {
        $festival = festival();
        $slot = slot($festival, ['room' => 'Hall']);

        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => [['id' => $slot->id, 'title' => 'Doors open', 'room' => 'Cellar', 'secret' => true, 'position' => 9], ['title' => 'New', 'room' => 'Cellar', 'confirmed' => true]]])->assertRedirect();
        expect($slot->refresh()->only('title', 'room', 'secret', 'position'))->toBe(['title' => 'Doors open', 'room' => 'Hall', 'secret' => false, 'position' => 1])
            ->and($festival->slots()->where('title', 'New')->sole()->only('room', 'confirmed'))->toBe(['room' => null, 'confirmed' => false]);

        switchTo(user('admin', 'admin@example.com'));
        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => [['id' => $slot->id, 'title' => 'Doors open', 'room' => 'Cellar'], ['title' => 'New']]])->assertRedirect();
        expect($slot->refresh()->room)->toBe('Cellar');
    });

    it('refuses the save of a page that another change made stale', function () {
        $festival = festival();
        $slot = slot($festival);
        $version = edited($festival)['$version'] ?? null;
        expect($version)->toBeString();
        $slot->update(['title' => 'Moved']);

        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => [['id' => $slot->id, 'title' => 'Mine']]], ['If-Match' => $version]);
        expect($slot->refresh()->title)->toBe('Moved');
    });

    it('stores and deletes the files of a related record', function () {
        $festival = festival();
        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => [['title' => 'Doors', 'poster' => waiting('slots.poster', png())]]])->assertRedirect();
        $path = (string) $festival->slots()->sole()->poster;
        Storage::disk('local')->assertExists($path);

        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'slots' => []])->assertRedirect();
        Storage::disk('local')->assertMissing($path);
    });
});

describe('items of a copy', function () {
    beforeEach(function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function table(Columns $festival): Table
            {
                return Table::make([TextColumn::make($festival->title)])->recordActions([
                    ReplicateAction::make()->copiedItems([$festival->slots, $festival->bands]),
                ]);
            }
        });
    });

    it('are new records in the same order, with the ones under them and the links of a join table', function () {
        $festival = festival();
        Storage::disk('local')->put($poster = kept('posters', 'a', 'png'), png());
        slot($festival, ['title' => 'Band', 'position' => 2, 'minutes' => 60, 'confirmed' => true]);
        $doors = slot($festival, ['position' => 1, 'poster' => $poster]);
        $doors->cues()->create(['name' => 'Lights']);
        slot($festival, ['title' => 'Aftershow', 'position' => 3, 'secret' => true]);
        $band = Band::query()->create(['name' => 'The Knights']);
        $festival->bands()->attach($band, ['fee' => 100]);

        $copy = copied($festival);

        expect($copy->slots()->orderBy('position')->get(['title', 'minutes', 'position', 'poster', 'confirmed'])->toArray())->toBe([
            ['title' => 'Doors', 'minutes' => 30, 'position' => 1, 'poster' => null, 'confirmed' => false],
            ['title' => 'Band', 'minutes' => 60, 'position' => 2, 'poster' => null, 'confirmed' => false],
        ])->and($copy->slots()->where('title', 'Doors')->sole()->cues()->pluck('name')->all())->toBe(['Lights'])
            ->and($copy->bands()->pluck('bands.id')->all())->toBe([$band->id])
            ->and($festival->slots()->count())->toBe(3)
            ->and(Cue::query()->count())->toBe(2)
            ->and(FestivalResource::$log)->toBe(['created Doors', 'created Band']);
        Storage::disk('local')->assertExists($poster);
    });

    it('stay behind for a user who may not create them, whom the toast tells', function () {
        $festival = festival();
        slot($festival);
        switchTo(user('proofreader', 'reader@example.com'));

        $copy = copied($festival);

        expect($copy->slots()->count())->toBe(0)->and(data_get(session('inertia.flash_data'), 'toasts.0.body'))->toBe('Midsummer (not copied: Slots)');
    });

    it('leaves nothing of the copy where one is refused', function () {
        $festival = festival();
        slot($festival, ['position' => 1]);
        slot($festival, ['title' => '', 'position' => 2]);

        postJson("/festival/festivals/{$festival->id}/actions/replicate")->assertJsonValidationErrors('slots.1.title');
        expect(Festival::query()->count())->toBe(1)->and(Slot::query()->count())->toBe(2);
    });

    it('change as the closure says', function () {
        app()->instance(FestivalResource::class, new class extends FestivalResource
        {
            public function table(Columns $festival): Table
            {
                return Table::make([TextColumn::make($festival->title)])->recordActions([
                    ReplicateAction::make()->copiedItems([$festival->slots])->mutateRecordDataUsing(fn (array $values): array => [
                        ...$values,
                        'slots' => Arr::map(Arr::array($values, 'slots'), fn (mixed $slot): array => [...(array) $slot, 'title' => 'Doors, day two']),
                    ]),
                ]);
            }
        });
        $festival = festival();
        slot($festival, ['minutes' => 45]);

        expect(copied($festival)->slots()->pluck('minutes', 'title')->all())->toBe(['Doors, day two' => 45]);
    });

    it('are no choices among many, which a copy keeps unless it leaves them out', function (string $excluded, int $kept) {
        app()->instance(FestivalResource::class, new class($excluded) extends FestivalResource
        {
            public function __construct(private readonly string $excluded) {}

            public function form(Columns $festival): Form
            {
                return Form::make([TextInput::make($festival->title)->required(), Select::belongsToMany($festival->bands->name)]);
            }

            public function table(Columns $festival): Table
            {
                return Table::make([TextColumn::make($festival->title)])->recordActions([
                    ReplicateAction::make()->excludedAttributes([$festival->input($this->excluded)]),
                ]);
            }
        });
        $festival = festival();
        $festival->bands()->attach(Band::query()->create(['name' => 'The Knights']), ['fee' => 100]);

        expect(copied($festival)->bands()->count())->toBe($kept);
    })->with(['kept' => ['notes', 1], 'left out' => ['bands', 0]]);
});

describe('items of a join table', function () {
    it('writes the row of each related record', function () {
        $festival = festival();
        [$ada, $grace] = [Band::query()->create(['name' => 'Ada']), Band::query()->create(['name' => 'Grace'])];
        $festival->bands()->attach($ada, ['fee' => 100, 'stage' => 'River']);

        expect(edited($festival)['bands'])->toBe([['id' => $ada->id, 'fee' => 100]]);
        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'bands' => [['id' => (string) $grace->id, 'fee' => 50], ['id' => $ada->id, 'fee' => 120, 'stage' => 'Forged']]])->assertRedirect();
        expect(DB::table('band_festival')->orderBy('band_id')->get(['band_id', 'fee', 'stage'])->map(fn (object $row): array => (array) $row)->all())->toBe([
            ['band_id' => $ada->id, 'fee' => 120, 'stage' => 'River'], ['band_id' => $grace->id, 'fee' => 50, 'stage' => 'Main'],
        ]);

        patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, 'bands' => []])->assertRedirect();
        expect($festival->bands()->count())->toBe(0);
    });

    it('takes a record once, and none that the user does not list', function () {
        [$open, $secret] = [Band::query()->create(['name' => 'Open']), Band::query()->create(['name' => 'Hidden', 'secret' => true])];
        $row = fn (Band $band): array => ['id' => $band->id, 'fee' => 1];

        postJson('/festival/festivals', ['title' => 'Midsummer', 'bands' => [$row($open), $row($open)]])->assertJsonValidationErrors('bands.1.id');
        postJson('/festival/festivals', ['title' => 'Midsummer', 'bands' => [$row($secret)]])->assertJsonValidationErrors('bands.0.id');
        expect(getJson('/festival/festivals/fields/bands.id/options')->assertOk()->json('*.label'))->toBe(['Open']);
    });
});

it("writes the items of a relation manager's form, and answers its editor on the owner's relation", function () {
    $band = Band::query()->create(['name' => 'Anvil']);
    $festival = festival();
    $band->festivals()->attach($festival, ['fee' => 1]);
    $kept = slot($festival);
    $gone = slot($festival, ['title' => 'Encore']);
    $relation = "/festival/bands/{$band->id}/relations/festivals";

    getJson("{$relation}/{$festival->id}")->assertOk()->assertJsonPath('record.slots.0.title', 'Doors');
    patchJson("{$relation}/{$festival->id}", ['title' => $festival->title, 'slots' => [['id' => $kept->id, 'title' => 'Doors open'], ['title' => '']]])->assertJsonValidationErrors('slots.1.title');
    patchJson("{$relation}/{$festival->id}", ['title' => $festival->title, 'slots' => [['id' => $kept->id, 'title' => 'Doors open'], ['title' => 'Set']]])->assertRedirect();
    expect($festival->slots()->orderBy('id')->pluck('title')->all())->toBe(['Doors open', 'Set'])->and($gone->fresh())->toBeNull();

    getJson("{$relation}/fields/programme/mentions?search=anv")->assertOk()->assertJsonPath('0.label', 'Anvil');
    getJson("{$relation}/fields/programme/blocks/band-card")->assertOk();
    postJson("{$relation}/fields/programme/blocks/band-card", ['name' => 'Ada'])->assertOk()->assertJsonPath('preview', '<b>Ada</b>');
    postJson("{$relation}/fields/programme/blocks/band-card/preview", ['name' => 'Ada'])->assertOk();

    // The owner comes first.
    $band->forceFill(['secret' => true])->save();
    getJson("{$relation}/fields/programme/mentions")->assertNotFound();
    postJson("{$relation}/fields/programme/blocks/band-card", ['name' => 'Ada'])->assertNotFound();
});

it('creates and edits an option of a block', function () {
    $form = data_get(wire(propsOf(get('/festival/festivals/create'), 'ResourcesCreateProps')), 'resource.form');
    expect((string) json_encode($form))->toContain('"createOptionForm":true,"editOptionForm":true');
    $url = '/festival/festivals/fields/sections.story.band_id/option-form';

    getJson($url)->assertOk()->assertJsonPath('heading', 'Create band');
    postJson($url, ['name' => 'Muse'])->assertStatus(302);
    $band = Band::query()->sole();
    expect(Session::get('inertia.flash_data.option'))->toBe(['label' => 'Muse', 'value' => (string) $band->id]);
    patchJson("{$url}/{$band->id}", ['name' => 'Blur'])->assertStatus(302);
    expect($band->refresh()->name)->toBe('Blur');
    getJson('/festival/festivals/fields/sections.heading.band_id/option-form')->assertNotFound();
});
