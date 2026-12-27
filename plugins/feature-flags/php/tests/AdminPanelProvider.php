<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags\Tests;

use Halogen\Eloquent\Columns;
use Halogen\FeatureFlags\FeatureFlags;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;
use Laravel\Pennant\Feature;
use Laravel\Pennant\GlobalScope;

final class AdminPanelProvider extends PanelProvider
{
    /** How often a rule ran. */
    public static int $checks = 0;

    public function register(): void
    {
        $this->booting(function (): void {
            Gate::policy(Member::class, MemberPolicy::class);
            Gate::define('open-admin', fn (Member $user): bool => true);
            Gate::define('viewFeatureFlags', fn (Member $user): bool => ! str_ends_with($user->email, '@reader.example'));
            Gate::define('manageFeatureFlags', fn (Member $user): bool => ! str_ends_with($user->email, '@board.example'));
            Feature::define('new-editor', function (Member $member): bool {
                self::$checks++;

                return true;
            });
            Feature::define('layout', fn (Member $member): string => 'compact');
            Feature::define('read-only', fn (GlobalScope $application): bool => false);
            Feature::define('beta', fn (): bool => false);
            Feature::define('team/billing', fn (Team $team): bool => false);
            Feature::define(NewCheckout::class);
        });
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->localeUsing(fn (): string => app()->getLocale())
            ->activityLog()
            ->resources([MemberResource::class])
            ->plugins([FeatureFlags::make()->featureScope((new Columns(Member::class))->email)]);
    }
}
