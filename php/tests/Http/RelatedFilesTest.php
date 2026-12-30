<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Festival\Slot;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\RosterTestCase;
use Illuminate\Support\Facades\Gate;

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
    $opening = kept('posters', 'a', 'png');
    $festival->slots()->createMany([
        ['title' => 'Opening', 'minutes' => 30, 'poster' => $opening, 'position' => 1],
        ['title' => 'Closing', 'minutes' => 30, 'poster' => kept('posters', 'b', 'png'), 'position' => 2],
    ]);
    actingAs($this->editor);

    foreach (['', '/edit'] as $page) {
        $policy->asked = [];
        $props = get("/roster/festivals/{$festival->id}{$page}")->assertOk()->inertiaProps();

        expect(data_get($props, 'record.slots.*.title'))->toBe(['Opening', 'Closing'])
            ->and(array_keys((array) ((array) data_get($props, 'fileUrls'))['slots.poster']))->toBe([$opening])
            ->and($policy->asked)->toBe(['Opening', 'Closing']);
    }
});
