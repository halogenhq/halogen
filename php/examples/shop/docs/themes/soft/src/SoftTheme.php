<?php

declare(strict_types=1);

namespace Acme\SoftTheme;

// #region extending/themes/7
use Halogen\Colors;
use Halogen\Schema\Density;
use Halogen\Theme;

final class SoftTheme
{
    public static function make(): Theme
    {
        return Theme::make('acme-halogen-soft-theme', contract: 3, directory: dirname(__DIR__).'/dist')
            ->density(Density::Compact)
            ->colors(Colors::make()->primary('#7c3aed'));
    }
}
// #endregion extending/themes/7
