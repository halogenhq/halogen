<?php

declare(strict_types=1);

namespace Halogen\Settings;

use Halogen\Panel;
use Halogen\Plugin;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Gate;

/** What the plugin directory's check boots, since an application extends `SettingsPage` and adds no plugin. */
final class CheckSettings implements Plugin
{
    public static function make(): self
    {
        Gate::define('viewCheckSettings', fn (Authenticatable $user): bool => true);

        return new self;
    }

    public function id(): string
    {
        return 'settings';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->pages([CheckSettingsPage::class]);
    }
}
