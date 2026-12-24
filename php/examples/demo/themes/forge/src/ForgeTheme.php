<?php

declare(strict_types=1);

namespace Themes\Forge;

use Halogen\Theme;

/** The Forge's house style, whose stylesheet is a copy of `examples/forge/theme/theme.css`. */
final class ForgeTheme
{
    public static function make(): Theme
    {
        return Theme::make('forge-theme', contract: 3, directory: dirname(__DIR__).'/dist');
    }
}
