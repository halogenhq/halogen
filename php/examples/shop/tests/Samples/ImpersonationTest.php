<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region users-and-access/impersonation/4
use App\Enums\Role;
use App\Models\User;
use Halogen\Events\ImpersonationStarted;
use Halogen\Events\ImpersonationStopped;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\delete;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

it('returns an admin from the account of a colleague', function () {
    $olivia = User::query()->where('role', Role::Admin)->firstOrFail();
    $sam = User::query()->where('role', Role::Staff)->firstOrFail();
    Event::fake([ImpersonationStarted::class, ImpersonationStopped::class]);
    actingAs($olivia);

    $link = (string) post("/admin/team/{$sam->id}/actions/impersonate")->headers->get('Location');
    get($link)->assertRedirect('/admin');
    assertAuthenticatedAs($sam);
    Event::assertDispatched(fn (ImpersonationStarted $event): bool => $event->actor === $olivia->id && $event->impersonated === $sam->id);

    delete('/admin/impersonation')->assertRedirect('/admin');
    assertAuthenticatedAs($olivia);
    Event::assertDispatched(fn (ImpersonationStopped $event): bool => $event->actor === $olivia->id && $event->impersonated === $sam->id);
});
// #endregion users-and-access/impersonation/4

beforeEach(fn () => Team::serve());
