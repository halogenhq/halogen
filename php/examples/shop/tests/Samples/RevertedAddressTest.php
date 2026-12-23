<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region testing/actions-and-accounts/email-change
use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\EmailChangeLink;
use Halogen\Accounts\EmailChangeNotice;
use Halogen\Events\EmailChangeReverted;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Notification;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;

it('takes a change of address back from the old one', function () {
    $sam = User::query()->where('role', Role::Staff)->firstOrFail();
    $old = $sam->email;
    Notification::fake();
    Event::fake([EmailChangeReverted::class]);
    actingAs($sam);
    patch('/admin/profile', ['name' => $sam->name, 'email' => 'sam@shop.test', 'current_password' => 'password']);

    $links = [];
    foreach ([EmailChangeLink::class, EmailChangeNotice::class] as $class) {
        Notification::assertSentOnDemand($class, function (EmailChangeLink|EmailChangeNotice $mail) use (&$links): bool {
            $links[$mail::class] = $mail->url;

            return true;
        });
    }
    get($links[EmailChangeLink::class])->assertRedirect('/admin');
    expect($sam->refresh()->email)->toBe('sam@shop.test');

    get($links[EmailChangeNotice::class])->assertRedirect();
    expect($sam->refresh()->email)->toBe($old);
    Event::assertDispatched(fn (EmailChangeReverted $event): bool => $event->actor === $sam->id);
});
// #endregion testing/actions-and-accounts/email-change

beforeEach(fn () => Addresses::serve());
