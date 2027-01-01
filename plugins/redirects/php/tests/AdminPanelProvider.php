<?php

declare(strict_types=1);

namespace Halogen\Redirects\Tests;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Redirects\Redirects;
use Illuminate\Support\Facades\Gate;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(function (): void {
            Gate::define('open-admin', fn (Member $user): bool => true);
            Gate::define('manageRedirects', fn (Member $user): bool => $user->role === 'editor');
            Gate::policy(Post::class, PostPolicy::class);
            if (config('redirects-tests.is_bare') !== true) {
                Gate::define('viewRedirects', fn (Member $user): bool => $user->role !== 'writer');
            }
        });
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->localeUsing(fn (): string => app()->getLocale())
            ->resources([PostResource::class])
            ->plugins([config('redirects-tests.is_bare') === true
                ? Redirects::make()
                : Redirects::make()->owner(Post::class)->externalOrigins(['https://shop.example'])->missingPages()]);
    }
}
