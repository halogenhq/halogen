<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Http\LiveRequests;
use Halogen\Http\RecordForm;
use Halogen\Tests\CommunityTestCase;
use Halogen\Tests\Fixtures\Admin\BookingResource;
use Halogen\Tests\Fixtures\Models\Booking;
use Halogen\Tests\Fixtures\Models\Member;
use Halogen\Tests\MigratedTables;
use Illuminate\Cache\RateLimiter;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Schema;
use Illuminate\Testing\TestResponse;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertDatabaseCount;
use function Pest\Laravel\assertDatabaseHas;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;
use function Pest\Laravel\travelTo;

uses(CommunityTestCase::class);

beforeEach(function () {
    travelTo('2026-03-10 23:00:00');
    actingAs(user('admin'));
});

/** @param array<string, mixed> $values */
function booking(array $values = []): Booking
{
    return Booking::query()->forceCreate(['title' => 'Meetup', 'tags' => [], ...$values])->refresh();
}

/** @return list<string> */
function refusals(mixed $response, string $field): array
{
    assert($response instanceof TestResponse);

    /** @var list<string> */
    return $response->json("errors.{$field}") ?? [];
}

it('passes the boot check with its tables', function () {
    /** @var CommunityTestCase $this */
    $this->assertPanelBoots('community');
});

it('refuses what the rules of a field refuse', function (string $field, mixed $value, string $message, array $with = []) {
    Member::query()->forceCreate(['handle' => 'ada', 'email' => 'ada@example.com', 'password' => 'x', 'plan' => 'free']);
    booking(['code' => 'taken']);

    $response = postJson('/community/bookings', ['title' => 'Meetup', ...$with, $field => $value])->assertUnprocessable();
    expect(refusals($response, $field))->toBe([$message]);
})->with([
    ['title', 'ab', 'The title field must be at least 3 characters.'],
    ['title', 'admin', 'The selected title is invalid.'],
    ['code', 'a-b', 'The door code field must only contain letters and numbers.'],
    ['code', 'Abc', 'The door code field format is invalid.'],
    ['code', 'taken', 'Another booking has this door code.'],
    ['email', 'ADA@example.com', 'The email has already been taken.'],
    ['email', 'x@example.com', 'The email field and backup email must be different.', ['backup_email' => 'x@example.com']],
    ['backup_email', null, 'The backup email field is required.', ['reserved' => 1, 'capacity' => 2]],
    ['backup_email', null, 'The backup email field is required.', ['paid' => true, 'price' => 20]],
    ['postal_code', '1234', 'The postal code field must be at least 5 characters.'],
    ['postal_code', '1234567', 'The postal code field must not be greater than 6 characters.'],
    ['postal_code', '12a45', 'The postal code field must be an integer.'],
    ['handle', 'ada', 'The selected handle is invalid.'],
    ['price', null, 'The price field is required.', ['paid' => true, 'backup_email' => 'x']],
    ['price', 12, 'The price field must be a multiple of 5.', ['paid' => true, 'backup_email' => 'x']],
    ['price', 20, 'The price field is prohibited unless paid is in true.', ['paid' => false]],
    ['reserved', 5, 'The reserved field must be less than or equal to 4.', ['capacity' => '4', 'backup_email' => 'x']],
    'a moment ago' => ['starts_at', '2026-03-11T02:59:59Z', 'The starts at field must be a date after now.'],
    ['closes_at', '2026-04-01T10:00:01Z', 'The closes at field must be a date before or equal to starts at.', ['starts_at' => '2026-04-01T10:00:00Z']],
    'today where the application is' => ['announced_on', '2026-03-10', 'The announced on field must be a date after today.'],
    ['pin', '1234', 'The pin field confirmation does not match.', ['pin_confirmation' => '4321', 'current_password' => 'secret-password']],
    ['current_password', null, 'The current password field is required.', ['pin' => '1234', 'pin_confirmation' => '1234']],
]);

it('takes what the rules leave free', function () {
    Member::query()->forceCreate(['handle' => 'ada', 'password' => 'x', 'plan' => 'pro']);
    booking(['code' => 'held', 'member_id' => Member::query()->value('id')]);

    postJson('/community/bookings', [
        'title' => '  Meetup ', 'code' => 'held', 'email' => 'Ada@Example.com', 'backup_email' => ' x ', 'postal_code' => '100-00 ', 'handle' => 'ada',
        'paid' => true, 'price' => '20', 'reserved' => 3, 'starts_at' => '2026-03-11T03:00:01Z', 'closes_at' => '2026-03-11T03:00:01Z', 'announced_on' => '2026-03-11',
        'tags' => ['rust', ' go '], 'remarks' => 'never read',
    ])->assertSessionHasNoErrors()->assertRedirect();

    $stored = Booking::query()->latest('id')->firstOrFail();
    expect($stored->only('title', 'code', 'email', 'backup_email', 'postal_code', 'price', 'reserved', 'tags', 'remarks', 'status'))->toBe([
        'title' => 'Meetup', 'code' => 'held', 'email' => 'ada@example.com', 'backup_email' => ' x ', 'postal_code' => '10000', 'price' => 2000,
        'reserved' => 3, 'tags' => ['rust', 'go'], 'remarks' => null, 'status' => 'new',
    ])->and(data_get(propsOf(get("/community/bookings/{$stored->id}/edit"), 'ResourcesEditProps'), 'record.price'))->toBe(20);
});

it('leaves a record whose key is 0 the value that it has', function () {
    // MySQL and MariaDB give a record inserted with 0 the next key.
    booking(['code' => 'first'])->forceFill(['id' => 0])->save();

    patchJson('/community/bookings/0', ['title' => 'Moved', 'code' => 'first'])->assertSessionHasNoErrors()->assertRedirect();
    expect(Booking::query()->findOrFail(0)->title)->toBe('Moved');
});

it('keeps the zero in front of a whole number that the column holds as text', function () {
    postJson('/community/bookings', ['title' => 'Meetup', 'postal_code' => '018989'])->assertSessionHasNoErrors()->assertRedirect();

    expect(Booking::query()->latest('id')->value('postal_code'))->toBe('018989');
});

it('runs a tag\'s rules on each tag, and on none of a list that is too long', function () {
    postJson('/community/bookings', ['title' => 'Meetup', 'tags' => ['rust', 'c++', 'postgres']])->assertUnprocessable()->assertJson(['errors' => [
        'tags.1' => ['The tags field must only contain letters, numbers, dashes, and underscores.'],
        'tags.2' => ['The tags field must not be greater than 5 characters.'],
    ]]);
    expect(array_keys((array) postJson('/community/bookings', ['title' => 'Meetup', 'tags' => ['+', '+', '+', '+', '+']])->json('errors')))->toBe(['tags']);
});

it('compares with what the record keeps, and with nothing of a field that submits none', function () {
    $booking = booking(['capacity' => 4]);

    patchJson("/community/bookings/{$booking->id}", ['title' => $booking->title, 'reserved' => 5, 'backup_email' => 'x'])->assertJsonValidationErrors('reserved');
    patchJson("/community/bookings/{$booking->id}", ['title' => $booking->title, 'reserved' => 5, 'capacity' => null, 'backup_email' => 'x'])->assertSessionHasNoErrors()->assertRedirect();
    patchJson("/community/bookings/{$booking->id}", ['title' => $booking->title, 'remarks' => 'Bye'])->assertJsonValidationErrors(['remarks' => 'The remarks field must start with one of the following: Hi, Hello.']);
});

it('shows a field that the policy keeps from the user, and writes nothing of it', function () {
    actingAs(user('editor', 'grace@example.com'));
    $booking = booking();
    $props = propsOf(get("/community/bookings/{$booking->id}/edit"), 'ResourcesEditProps');
    /** @var list<stdClass> $components */
    $components = data_get($props, 'resource.form.components');
    $status = array_find($components, fn (stdClass $field): bool => $field->name === 'status');

    expect($status)->toHaveProperties(['readOnly' => true])->and(data_get($props, 'record.status'))->toBe('new');
    patchJson("/community/bookings/{$booking->id}", ['status' => 'open', 'title' => 'Renamed'])->assertRedirect();
    expect($booking->refresh()->only('status', 'title'))->toBe(['status' => 'new', 'title' => 'Renamed']);
});

it('checks the fields that a live validation names, and writes nothing', function () {
    $booking = booking(['code' => 'taken']);
    $ask = fn (string $only, array $values, ?Booking $on = null) => $on === null
        ? postJson('/community/bookings', $values, ['Precognition' => 'true', 'Precognition-Validate-Only' => $only])
        : patchJson("/community/bookings/{$on->id}", $values, ['Precognition' => 'true', 'Precognition-Validate-Only' => $only]);

    $refused = $ask('code', ['title' => '', 'code' => 'taken'])->assertUnprocessable()->assertHeader('Precognition', 'true')->assertHeaderMissing('Precognition-Success');
    expect($refused->json('errors'))->toBe(['code' => ['Another booking has this door code.']])->and((string) $refused->headers->get('Vary'))->toContain('Precognition');
    $ask('code', ['title' => '', 'code' => 'free'])->assertNoContent()->assertHeader('Precognition-Success', 'true')->assertCookieMissing('laravel_session');
    $ask('code', ['code' => 'taken'], $booking)->assertNoContent();
    // A name covers what is in it, and an item's field that was named alone.
    expect(array_keys((array) $ask('tags', ['title' => '', 'tags' => ['ok', '+']])->json('errors')))->toBe(['tags.1']);
    $ask('tags.0', ['tags' => ['ok', '+']])->assertNoContent();
    $ask('member_id', ['member_id' => 99])->assertJsonValidationErrors('member_id');
    postJson('/community/bookings', ['title' => 'Fine'], ['Precognition' => 'true'])->assertNoContent();
    patchJson("/community/bookings/{$booking->id}", ['title' => ''], ['Precognition' => 'true'])->assertJsonValidationErrors('title');

    assertDatabaseCount('bookings', 1);
    expect($booking->refresh()->only('title', 'code'))->toBe(['title' => 'Meetup', 'code' => 'taken']);
});

it('answers a live validation of a record that the user may not save as the save', function () {
    $booking = booking(['status' => 'closed']);

    patchJson("/community/bookings/{$booking->id}", ['title' => 'Fine'], ['Precognition' => 'true'])->assertForbidden()->assertHeader('Precognition', 'true');
    patchJson('/community/bookings/99', ['title' => 'Fine'], ['Precognition' => 'true'])->assertNotFound();
});

it('gives live validation and live fields one budget a minute, which no save spends', function () {
    foreach (range(1, 59) as $ignored) {
        postJson('/community/bookings', ['title' => 'Fine'], ['Precognition' => 'true'])->assertNoContent();
    }
    $live = ['action' => 'create', 'field' => 'title', 'state' => []];
    postJson('/community/bookings/form-state', $live)->assertOk();
    postJson('/community/bookings/form-state', $live)->assertTooManyRequests();
    postJson('/community/bookings', ['title' => 'Fine'], ['Precognition' => 'true'])->assertTooManyRequests()->assertHeader('Precognition', 'true');
    postJson('/community/bookings', ['title' => 'Fine'])->assertRedirect();
    session()->flush();
    actingAs(user('admin', 'grace@example.com'));
    postJson('/community/bookings', ['title' => 'Fine'], ['Precognition' => 'true'])->assertNoContent();
});

it('takes the current password of the user five times a minute', function () {
    $booking = booking();
    $save = fn (string $password) => patchJson("/community/bookings/{$booking->id}", ['title' => $booking->title, 'pin' => '1234', 'pin_confirmation' => '1234', 'current_password' => $password]);

    // Neither a live validation nor a form with another error spends a try.
    patchJson("/community/bookings/{$booking->id}", ['title' => $booking->title, 'pin' => '1234', 'pin_confirmation' => '1234', 'current_password' => 'wrong'], ['Precognition' => 'true'])->assertNoContent();
    patchJson("/community/bookings/{$booking->id}", ['title' => '', 'pin' => '1234', 'pin_confirmation' => '1234', 'current_password' => 'wrong'])->assertOnlyJsonValidationErrors('title');
    foreach (range(1, 4) as $ignored) {
        expect(refusals($save('wrong'), 'current_password'))->toBe(['The password is incorrect.']);
    }
    expect($booking->refresh()->pin)->toBeNull();
    $save('secret-password')->assertRedirect();
    expect(Hash::check('1234', (string) $booking->refresh()->pin))->toBeTrue();
    $save('secret-password')->assertTooManyRequests()->assertHeader('Retry-After');

    $response = from("/community/bookings/{$booking->id}/edit")->patch("/community/bookings/{$booking->id}", ['title' => $booking->title, 'pin' => '1', 'pin_confirmation' => '1', 'current_password' => 'secret-password'], ['X-Inertia' => 'true']);
    $response->assertRedirect("/community/bookings/{$booking->id}/edit");
    expect(data_get(session('inertia.flash_data'), 'toasts.0.title'))->toBe('Too many attempts');
});

it('counts a try where the cache is in the write\'s database', function () {
    config(['cache.default' => 'database']);
    MigratedTables::$paths = [];
    Schema::create('cache', function (Blueprint $table) {
        $table->string('key')->primary();
        $table->mediumText('value');
        $table->integer('expiration');
    });
    Schema::create('cache_locks', function (Blueprint $table) {
        $table->string('key')->primary();
        $table->string('owner');
        $table->integer('expiration');
    });
    app()->forgetInstance(RateLimiter::class);
    app(RateLimiter::class)->for(LiveRequests::LIMITER, LiveRequests::limit(...));
    $booking = booking();
    foreach (range(1, 5) as $ignored) {
        patchJson("/community/bookings/{$booking->id}", ['title' => $booking->title, 'pin' => '1', 'pin_confirmation' => '1', 'current_password' => 'wrong'])->assertUnprocessable();
    }
    patchJson("/community/bookings/{$booking->id}", ['title' => $booking->title, 'pin' => '1', 'pin_confirmation' => '1', 'current_password' => 'secret-password'])->assertTooManyRequests();
    expect(DB::table('cache')->count())->toBeGreaterThan(0);
});

it('fills other fields as a live field changes, and writes nothing', function () {
    $member = Member::query()->forceCreate(['handle' => 'ada', 'password' => 'x', 'age' => 36]);
    $booking = booking(['capacity' => 4]);
    $change = fn (array $with) => postJson('/community/bookings/form-state', ['action' => 'update', 'key' => $booking->id, 'field' => 'member_id', ...$with]);

    $change(['state' => ['member_id' => $member->id]])->assertOk()->assertExactJson([
        'state' => ['capacity' => 36, 'status' => 'taken'],
        'fields' => ['code' => ['options' => [['value' => 'a', 'label' => 'A']], 'required' => true], 'pin' => ['hidden' => true]],
    ])->assertCookieMissing('laravel_session');
    // A record out of the user's reach, and a value of another kind, read as nothing.
    foreach ([99, [$member->id], null] as $id) {
        $change(['state' => ['member_id' => $id]])->assertOk()->assertJsonPath('state.capacity', null);
    }
    postJson('/community/bookings/form-state', ['action' => 'create', 'field' => 'title', 'state' => ['price' => '5']])->assertOk()
        ->assertExactJson(['state' => ['price' => 0, 'starts_at' => '2026-03-11T03:00:00Z']]);
    expect($booking->refresh()->capacity)->toBe(4)->and(DB::table('bookings')->count())->toBe(1);

    /** @var CommunityTestCase $this */
    $bookings = $this->panel('community')->resource(BookingResource::class);
    $bookings->formState('member_id', ['member_id' => $member->id])->assertOk()->assertJsonPath('state.capacity', 36);
    $bookings->formState('member_id', ['member_id' => $member->id], $booking)->assertOk()->assertJsonPath('state.capacity', 36);
});

it('changes no field that the user may not, and answers for no other', function () {
    $booking = booking();
    actingAs(user('editor', 'grace@example.com'));
    $ask = fn (array $with) => postJson('/community/bookings/form-state', ['action' => 'update', 'key' => $booking->id, 'field' => 'member_id', 'state' => [], ...$with]);

    expect($ask([])->assertOk()->json('state'))->toBe(['capacity' => null]);
    $ask(['field' => 'code'])->assertNotFound();
    $ask(['field' => 'nothing'])->assertNotFound();
    $ask(['key' => 99])->assertNotFound();
    $ask(['key' => null])->assertNotFound();
    $ask(['action' => 'delete'])->assertUnprocessable();
    $booking->forceFill(['status' => 'closed'])->save();
    $ask([])->assertForbidden();
});

it('leaves the host\'s own requests as its middleware makes them', function () {
    Route::post('/notes', fn (Request $request) => $request->input('text'));

    expect(postJson('/notes', ['text' => ' a '])->assertOk()->getContent())->toBe('a');
});

it('takes the form of a related record as its own page does', function () {
    $booking = booking(['code' => 'taken']);
    $url = '/community/bookings/fields/rebooked_id/option-form';
    $live = ['Precognition' => 'true', 'Precognition-Validate-Only' => 'title,code'];

    postJson($url, ['title' => 'ab', 'code' => 'taken', 'capacity' => 'x'], $live)->assertJsonValidationErrors(['title', 'code'])->assertJsonMissingValidationErrors('capacity');
    postJson($url, ['title' => 'Fine'], $live)->assertNoContent()->assertHeader('Precognition-Success', 'true');
    patchJson("{$url}/{$booking->id}", ['title' => 'Fine'], $live)->assertNoContent();
    $closed = booking(['status' => 'closed']);
    patchJson("{$url}/{$closed->id}", ['title' => 'Fine'], $live)->assertForbidden();
    expect(DB::table('bookings')->pluck('title')->all())->toBe(['Meetup', 'Meetup']);

    // The field keeps its spaces, as `withoutTrim()` says, and the title doesn't.
    postJson($url, ['title' => ' Spaced ', 'backup_email' => ' b '])->assertStatus(302);
    assertDatabaseHas('bookings', ['title' => 'Spaced', 'backup_email' => ' b ']);
    patchJson("{$url}/{$booking->id}", ['title' => $booking->title, 'backup_email' => ' c '])->assertStatus(302);
    expect($booking->refresh()->backup_email)->toBe(' c ');
});

it('counts the tries and the live validations of a related record with those of the page', function () {
    $booking = booking();
    $url = "/community/bookings/fields/rebooked_id/option-form/{$booking->id}";
    $pin = fn (string $password): array => ['title' => $booking->title, 'pin' => '1234', 'pin_confirmation' => '1234', 'current_password' => $password];

    patchJson($url, $pin('wrong'), ['Precognition' => 'true'])->assertNoContent();
    foreach (range(1, 4) as $ignored) {
        patchJson($url, $pin('wrong'))->assertOnlyJsonValidationErrors('current_password');
    }
    expect($booking->refresh()->pin)->toBeNull();
    patchJson("/community/bookings/{$booking->id}", $pin('secret-password'))->assertRedirect();
    patchJson($url, $pin('secret-password'))->assertTooManyRequests();
    postJson('/community/bookings/fields/rebooked_id/option-form', [...$pin('secret-password'), 'title' => 'Fine'])->assertTooManyRequests();
    assertDatabaseCount('bookings', 1);

    foreach (range(1, 59) as $ignored) {
        patchJson($url, ['title' => 'Fine'], ['Precognition' => 'true'])->assertNoContent();
    }
    patchJson($url, ['title' => 'Fine'], ['Precognition' => 'true'])->assertTooManyRequests();
});

it('opens nothing from a choice that the user may not change', function () {
    $member = Member::query()->forceCreate(['handle' => 'ada', 'email' => 'ada@example.com', 'password' => 'x']);
    $base = '/community/bookings/fields/guest_id';
    $urls = ["{$base}/options", "{$base}/table", "{$base}/option-form", "{$base}/option-form/{$member->id}"];
    $modals = fn (): array => array_keys(array_intersect_key(
        (array) data_get(shownFields(data_get(wire(propsOf(get('/community/bookings/create'), 'ResourcesCreateProps')), 'resource.form.components')), 'guest_id'),
        array_flip(['createOptionForm', 'editOptionForm', 'tableSelect', 'readOnly']),
    ));

    array_map(fn (string $url) => getJson($url)->assertOk(), $urls);
    expect($modals())->toEqualCanonicalizing(['createOptionForm', 'editOptionForm', 'tableSelect']);
    session()->flush();
    actingAs(user('editor', 'grace@example.com'));
    array_map(fn (string $url) => getJson($url)->assertForbidden(), $urls);
    postJson("{$base}/option-form", ['handle' => 'eve'])->assertForbidden();
    expect($modals())->toBe(['readOnly']);
});

it('reads what a field offers without writing the session', function () {
    foreach (['options', 'option-form', 'table'] as $path) {
        $response = getJson("/community/bookings/fields/guest_id/{$path}")->assertOk();
        expect($response->headers->getCookies())->toBe([]);
    }
});

it('keeps a field that the own form locks out of the form that takes its place', function () {
    // The request makes the panel current.
    get('/community/bookings/create')->assertOk();
    $columns = new Columns(Booking::class);
    $names = fn (): array => array_map(fn (Field $field): string => $field->name(), app(RecordForm::class)->fields(
        new BookingResource,
        null,
        Form::make([TextInput::make($columns->title), Select::relationship($columns->guest->handle)]),
    ));

    expect($names())->toBe(['title', 'guest_id']);
    actingAs(user('editor', 'grace@example.com'));
    expect($names())->toBe(['title']);
});
