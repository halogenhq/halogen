<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Http\RecordForm;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Tests\CommunityTestCase;
use Halogen\Tests\Fixtures\Models\Member;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Hash;
use Illuminate\Validation\ValidationException;

use function Halogen\Form\field;
use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(CommunityTestCase::class);

beforeEach(fn () => actingAs(user('admin')));

/** @param array<string, mixed> $attributes */
function member(array $attributes = []): Member
{
    return Member::query()->forceCreate(['handle' => 'ada', 'password' => 'secret-password', 'agreed' => true, ...$attributes])->refresh();
}

it('passes the boot check with its tables', function () {
    /** @var CommunityTestCase $this */
    $this->assertPanelBoots('community');
});

it('writes a form with its defaults, and null or an empty text for a blank', function () {
    postJson('/community/members', ['handle' => 'ada', 'password' => 'secret-password', 'agreed' => true, 'bio' => null, 'quote' => null, 'age' => null])
        ->assertRedirect();

    $member = Member::query()->sole();
    expect($member->only('handle', 'bio', 'quote', 'age', 'plan', 'subscribed', 'agreed'))->toBe([
        'handle' => 'ada', 'bio' => '', 'quote' => null, 'age' => null, 'plan' => 'free', 'subscribed' => false, 'agreed' => true,
    ])->and(Hash::check('secret-password', $member->password))->toBeTrue();
});

it('validates each field by what its setters say', function () {
    member(['email' => 'ada@example.com']);

    postJson('/community/members', [
        'handle' => 'ada', 'email' => 'ada@example.com', 'bio' => str_repeat('x', 21), 'age' => 15, 'joined_at' => '2025-12-31T14:59:59Z',
        'renews_at' => '2026-02-30', 'born_on' => '2000-01-01T00:00:00Z', 'plan' => 'pro', 'subscribed' => true,
    ])->assertUnprocessable()->assertOnlyJsonValidationErrors([
        'handle', 'email', 'password', 'bio', 'age', 'website', 'agreed', 'joined_at', 'renews_at', 'born_on',
    ]);
    // The picker's time zone, where this is already 2026.
    postJson('/community/members', ['joined_at' => '2025-12-31T15:00:00Z', 'website' => 'javascript:alert(1)', 'plan' => 'pro', 'email' => 'ada'])
        ->assertJsonMissingValidationErrors('joined_at')->assertJsonValidationErrors(['website', 'email']);
});

it('takes nothing for a field that is hidden, disabled or read-only', function () {
    $member = member(['note' => 'Vetted', 'website' => 'https://ada.example']);

    patchJson("/community/members/{$member->id}", [
        'handle' => 'mallory', 'note' => 'Changed', 'website' => 'https://mallory.example', 'subscribed' => true, 'plan' => 'free',
    ])->assertRedirect();

    expect($member->refresh()->only('handle', 'note', 'website', 'subscribed'))
        ->toBe(['handle' => 'ada', 'note' => 'Vetted', 'website' => 'https://ada.example', 'subscribed' => true]);
});

it('reads the conditions of an update over the values that it leaves out', function () {
    $member = member(['plan' => 'pro']);

    patchJson("/community/members/{$member->id}", ['subscribed' => true])->assertJsonValidationErrors('website');
    patchJson("/community/members/{$member->id}", ['subscribed' => true, 'website' => 'https://ada.example'])->assertRedirect();
    patchJson("/community/members/{$member->id}?_section=1", ['subscribed' => true])->assertRedirect();
});

it('keeps a password that the user leaves blank, and shows it to no page', function () {
    $member = member();
    $stored = $member->password;

    patchJson("/community/members/{$member->id}", ['password' => null, 'bio' => 'Hello'])->assertRedirect();
    expect($member->refresh()->only('password', 'bio'))->toBe(['password' => $stored, 'bio' => 'Hello']);

    patchJson("/community/members/{$member->id}", ['password' => 'another-password'], ['If-Match' => etag($member, 'stale')]);
    $html = (string) get("/community/members/{$member->id}/edit")->assertOk()->getContent();
    expect(array_map(fn (string $text): bool => str_contains(stripslashes($html), $text), ['conflict', $stored]))->toBe([true, false]);
    expect($member->refresh()->password)->toBe($stored);
});

it('lets a record keep its own unique value', function () {
    $member = member(['email' => 'ada@example.com']);

    patchJson("/community/members/{$member->id}", ['email' => 'ada@example.com'])->assertRedirect();
});

it('stores a time in the application\'s time zone, and shows the same day everywhere', function () {
    postJson('/community/members', [
        'handle' => 'ada', 'password' => 'secret-password', 'agreed' => true,
        'joined_at' => '2026-03-01T02:30:00.000Z', 'renews_at' => '2027-03-01', 'born_on' => '1990-12-10',
    ])->assertRedirect();
    $member = Member::query()->sole();

    expect((array) DB::table('members')->first(['joined_at', 'renews_at', 'born_on']))->toMatchArray([
        'joined_at' => '2026-02-28 21:30:00', 'renews_at' => '2027-02-28 19:00:00',
    ])->and($member->born_on?->format('Y-m-d'))->toBe('1990-12-10');
    expect(data_get(propsOf(get("/community/members/{$member->id}/edit"), 'ResourcesEditProps'), 'record'))->toHaveProperties([
        'joined_at' => '2026-03-01T02:30:00Z', 'renews_at' => '2027-03-01T00:00:00Z', 'born_on' => '1990-12-10',
    ]);
    expect(data_get(propsOf(get('/community/members'), 'ResourcesIndexProps'), 'records.data.0.born_on'))->toBe('1990-12-10');
});

it('keeps the time behind a day that nobody picked anew', function () {
    $member = member(['renews_at' => '2026-12-02 11:05:00']);
    $shown = data_get(propsOf(get("/community/members/{$member->id}/edit"), 'ResourcesEditProps'), 'record.renews_at');

    patchJson("/community/members/{$member->id}", ['bio' => 'Hello', 'renews_at' => $shown])->assertRedirect();
    expect(DB::table('members')->value('renews_at'))->toBe('2026-12-02 11:05:00');

    patchJson("/community/members/{$member->id}", ['renews_at' => '2026-12-03'])->assertRedirect();
    expect(DB::table('members')->value('renews_at'))->toBe('2026-12-02 19:00:00');
});

it('leaves the column to its own default on a create that may not write the field', function () {
    app()->instance(PanelDefinition::class, app(Panels::class)->get('community'));
    $resource = new /** @extends Halogen\Resource<Member> */ class extends Resource
    {
        protected string $model = Member::class;

        public function form(Columns $member): Form
        {
            return Form::make([
                TextInput::make($member->handle)->default('ada'),
                TextInput::make($member->plan)->default('pro')->readOnly(),
                TextInput::make($member->bio)->default('Hi')->disabled(),
                TextInput::make($member->quote)->default('Hi')->hiddenOn(Operation::Create),
            ]);
        }

        public function table(Columns $member): Table
        {
            return Table::make([]);
        }
    };

    expect(app(RecordForm::class)->validate(['plan' => 'max'], $resource, null))->toBe(['handle' => 'ada']);
});

it('refuses a form whose conditions never settle', function () {
    app()->instance(PanelDefinition::class, app(Panels::class)->get('community'));
    $resource = new /** @extends Halogen\Resource<Member> */ class extends Resource
    {
        protected string $model = Member::class;

        public function form(Columns $member): Form
        {
            return Form::make([TextInput::make($member->quote)->visibleWhen(field($member->quote)->blank())]);
        }

        public function table(Columns $member): Table
        {
            return Table::make([]);
        }
    };

    expect(fn () => app(RecordForm::class)->validate(['quote' => 'Hello'], $resource, null))
        ->toThrow(ValidationException::class, "The quote field can't be worked out. Tell an admin.");
});
