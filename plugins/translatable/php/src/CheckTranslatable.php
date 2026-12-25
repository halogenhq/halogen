<?php

declare(strict_types=1);

namespace Halogen\Translatable;

use Halogen\Panel;

/** The panel that the plugin directory's check boots, since only an application names the driver. */
final class CheckTranslatable
{
    public static function on(Panel $panel): Panel
    {
        return $panel
            ->contentLocale('en', 'English')
            ->contentLocale('vi', 'Tiếng Việt')
            ->translationDriver(TranslatableDriver::class);
    }
}
