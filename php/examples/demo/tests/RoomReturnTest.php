<?php

declare(strict_types=1);

use App\Admin\PersonaRoles;
use App\Admin\RoomReturn;
use App\Enums\Role;
use App\Models\Meetup;
use App\Models\Venue;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

it('brings what the Signature plugin boots with', function () {
    TestCase::assertPluginConforms('signature', base_path('../../../plugins/signature/php/resources/js/halogen'));
});

/** @param array<string, mixed> $changes */
function heldMeetup(int $hours, array $changes = []): Meetup
{
    // Venues book by the quarter hour.
    $start = now()->subHours($hours)->startOfHour();

    return Meetup::query()->forceCreate(['title' => 'Rust night', 'venue_id' => Venue::query()->firstOrFail()->id, 'starts_at' => $start, 'ends_at' => $start->copy()->addHours(2), 'languages' => ['vi'], ...$changes]);
}

/**
 * The organiser passes the tablet to the caretaker, who signs.
 *
 * @return TestResponse<Response>
 */
function handBack(Meetup $meetup): TestResponse
{
    $picture = UploadedFile::fake()->image('signature.png', 40, 20);
    $token = post("/admin/forge/uploads?resource=meetups&record={$meetup->id}&action=hand-back-room&field=room_return", ['file' => $picture], ['Accept' => 'application/json'])->assertOk()->json('token');

    return postJson("/admin/forge/meetups/{$meetup->id}/actions/hand-back-room", ['room_return' => ['signer' => 'Quang Dinh', 'method' => 'drawn', 'upload' => $token]]);
}

it('keeps the signature of the caretaker who takes the room back', function () {
    $organiser = actAs(Role::Moderator);
    $meetup = heldMeetup(4);
    handBack($meetup)->assertRedirect()->assertSessionHasNoErrors();

    $signed = RoomReturn::signature()->find($meetup);
    expect($signed?->signer)->toBe('Quang Dinh')
        ->and($signed?->statement)->toBe('The room was returned in good order.')
        ->and($signed?->collected_by)->toBe((string) $organiser->id)
        ->and($signed?->picture())->toStartWith("\x89PNG");
});

it('hands a room back once a meetup took place in it', function (Closure $meetup, bool $isOffered) {
    actAs(Role::Moderator);
    $page = get("/admin/forge/meetups/{$meetup()->id}")->assertOk();

    expect(array_column($page->inertiaProps('headerActions'), 'name'))->toBe($isOffered ? ['hand-back-room'] : []);
})->with([
    'over' => [fn (): Meetup => heldMeetup(4), true],
    'still to come' => [fn (): Meetup => heldMeetup(-4), false],
    'called off' => [fn (): Meetup => heldMeetup(4, ['cancelled_at' => now()]), false],
    'online' => [fn (): Meetup => heldMeetup(4, ['venue_id' => null, 'online' => true]), false],
]);

it('keeps a signature with its own evening', function () {
    actAs(Role::Moderator);
    $meetup = heldMeetup(4);
    handBack($meetup)->assertRedirect()->assertSessionHasNoErrors();
    $signed = RoomReturn::signature()->find($meetup);

    postJson("/admin/forge/meetups/{$meetup->id}/actions/replicate")->assertRedirect()->assertSessionHasNoErrors();
    $next = Meetup::query()->latest('id')->firstOrFail();
    expect($next->id)->not->toBe($meetup->id)->and(RoomReturn::signature()->isSigned($next))->toBeFalse();

    postJson("/admin/forge/meetups/{$meetup->id}/actions/delete")->assertRedirect()->assertSessionHasNoErrors();
    expect(RoomReturn::signature()->isSigned($meetup))->toBeFalse();
    Storage::disk('local')->assertMissing((string) $signed?->path);
});

it('clears no signature for an editor whose role lacks the ability', function () {
    actAs(Role::Moderator);
    $meetup = heldMeetup(4);
    handBack($meetup)->assertRedirect()->assertSessionHasNoErrors();
    $isClearable = fn (): mixed => get("/admin/forge/meetups/{$meetup->id}/edit")->assertOk()->inertiaProps('record.room_return.clearable');
    actAs(Role::Editor);
    expect($isClearable())->toBeTrue();

    app(PersonaRoles::class)->of(Role::Editor)->revokePermissionTo('MeetupPolicy::clear_room_return');
    actAs(Role::Editor);
    expect($isClearable())->toBeFalse();
});
