<?php

declare(strict_types=1);

namespace Tests\Samples;

use Docs\CustomPages\Settings\AppServiceProvider;
use Docs\CustomPages\Settings\SettingsPage;
use Tests\ServesPanel;

/** The settings of the page on custom pages. */
final class Settings
{
    public static function serve(): void
    {
        app()->register(AppServiceProvider::class);
        ServesPanel::serve(ServesPanel::panel()->pages([SettingsPage::class]));
    }
}
