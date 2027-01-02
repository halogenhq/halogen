<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Festival\Gig;
use Halogen\Tests\Fixtures\Festival\Hall;
use Halogen\Tests\Fixtures\Festival\Slot;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\RosterTestCase;
use Halogen\Tests\WireTestCase;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Storage;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(RosterTestCase::class);

it('shows the private file of a related record to whom its own policy lets view it', function () {
    /** @var RosterTestCase $this */
    $policy = new class
    {
        /** @var list<string> */
        public array $asked = [];

        public function viewAny(User $user): bool
        {
            return true;
        }

        public function view(User $user, Slot $slot): bool
        {
            $this->asked[] = $slot->title;

            return $slot->title === 'Opening';
        }

        public function update(User $user, Slot $slot): bool
        {
            return true;
        }
    };
    app()->instance($policy::class, $policy);
    Gate::policy(Slot::class, $policy::class);
    $festival = festival();
    [$opening, $closing] = [kept('posters', 'a', 'png'), kept('posters', 'b', 'png')];
    foreach ([$opening, $closing] as $poster) {
        Storage::disk('local')->put($poster, png());
    }
    $festival->slots()->createMany([
        ['title' => 'Opening', 'minutes' => 30, 'poster' => $opening, 'position' => 1],
        ['title' => 'Closing', 'minutes' => 30, 'poster' => $closing, 'position' => 2],
    ]);
    actingAs($this->editor);

    foreach (['', '/edit'] as $page) {
        $policy->asked = [];
        $props = get("/roster/festivals/{$festival->id}{$page}")->assertOk()->inertiaProps();

        expect(data_get($props, 'record.slots.*.title'))->toBe(['Opening', 'Closing'])
            ->and(array_keys((array) ((array) data_get($props, 'fileUrls'))['slots.poster']))->toBe([$opening])
            ->and($policy->asked)->toBe(['Opening', 'Closing']);
    }

    // A script has the address of the file that the API then serves it, and of no other.
    $path = "/roster/api/festivals/{$festival->id}";
    $policy->asked = [];
    WireTestCase::wire($this->token, 'GET', $path)->assertOk()->assertJsonPath('slots.*.poster', ["http://localhost{$path}/files/slots.0.poster", null]);
    expect($policy->asked)->toBe(['Opening', 'Closing']);
    WireTestCase::wire($this->token, 'GET', "{$path}/files/slots.0.poster")->assertOk();
    WireTestCase::wire($this->token, 'GET', "{$path}/files/slots.1.poster")->assertNotFound();
});

it('reads the related record of a layout in the API, with its file, as its own policy decides', function () {
    /** @var RosterTestCase $this */
    $plan = kept('plans', 'a', 'png');
    Storage::disk('local')->put($plan, png());
    $hall = Hall::query()->create(['name' => 'Roundhouse', 'email' => 'desk@roundhouse.test', 'plan' => $plan]);
    $gig = Gig::query()->create(['title' => 'Opening', 'hall_id' => $hall->id]);
    $path = "/roster/api/gigs/{$gig->id}";

    WireTestCase::wire($this->token, 'GET', $path)->assertOk()
        ->assertJsonPath('hall.name', 'Roundhouse')
        ->assertJsonPath('hall.plan', "http://localhost{$path}/files/hall.plan")
        ->assertJsonPath('promoter', null);
    WireTestCase::wire($this->token, 'GET', "{$path}/files/hall.plan")->assertOk();

    $stringer = WireTestCase::token(WireTestCase::editor('stringer'), 'roster');
    WireTestCase::wire($stringer, 'GET', $path)->assertOk()->assertJsonPath('title', 'Opening')->assertJsonMissingPath('hall');
    WireTestCase::wire($stringer, 'GET', "{$path}/files/hall.plan")->assertNotFound();
});
