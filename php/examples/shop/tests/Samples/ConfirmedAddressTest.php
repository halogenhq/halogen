<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region users-and-access/profile/email-change-4
use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\EmailChangeLink;
use Halogen\Events\EmailChanged;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Notification;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;

it('keeps the old address until the link is opened', function () {
    $sam = User::query()->where('role', Role::Staff)->firstOrFail();
    Notification::fake();
    Event::fake([EmailChanged::class]);
    actingAs($sam);

    patch('/admin/profile', ['name' => $sam->name, 'email' => 'sam@shop.test', 'current_password' => 'password'])
        ->assertRedirect('/admin/profile');
    expect($sam->refresh()->email)->not->toBe('sam@shop.test');

    Notification::assertSentOnDemand(EmailChangeLink::class, function (EmailChangeLink $mail): bool {
        get($mail->url)->assertRedirect('/admin');

        return $mail->email === 'sam@shop.test';
    });
    expect($sam->refresh()->email)->toBe('sam@shop.test');
    Event::assertDispatched(fn (EmailChanged $event): bool => $event->actor === $sam->id);
});
// #endregion users-and-access/profile/email-change-4

beforeEach(fn () => Addresses::serve());
