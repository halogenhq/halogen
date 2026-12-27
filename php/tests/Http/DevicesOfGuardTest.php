<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Lounge\Patron;
use Halogen\Tests\StaffLoungeTestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(StaffLoungeTestCase::class);

// Laravel writes the ID of the default guard's user in a session's row, and a page of the site has another default.
it('lists no devices of a guard that is not the default', function () {
    keepsSessions();
    $ada = Patron::join();
    leavesSession('phone', $ada->id);
    actingAs($ada, 'staff');

    expect(get('/lounge/profile')->assertOk()->inertiaProps('devices'))->toBe(['logoutUrl' => 'http://localhost/lounge/devices']);
});
