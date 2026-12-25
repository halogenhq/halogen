<?php

declare(strict_types=1);

namespace Halogen\Permissions\Tests;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Permissions\Permissions;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

/** A panel whose publications each keep their own roles. */
final class NewsroomPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(function (): void {
            Gate::define('open-newsroom', fn (Member $user): bool => $user->name !== 'Stray');
            Gate::policy(Member::class, MemberPolicy::class);
        });
    }

    public function panel(): Panel
    {
        return Panel::make('newsroom')
            ->renderer(React::class)
            ->accessFor('open-newsroom')
            ->tenant(Publication::class)
            ->activityLog()
            ->resources([MemberResource::class, PostResource::class])
            ->plugins([Permissions::make()]);
    }
}
