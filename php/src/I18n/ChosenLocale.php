<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Halogen\PanelDefinition;
use Illuminate\Http\Request;

/** The language that the user chose in the user menu, which their browser keeps. */
final class ChosenLocale
{
    /** @internal */
    public const string COOKIE = 'halogen_locale';

    /** Null for one that the panel doesn't offer. */
    public static function of(Request $request): ?string
    {
        $chosen = $request->cookie(self::COOKIE);

        return is_string($chosen) && in_array($chosen, app(PanelDefinition::class)->languages->offered, true) ? $chosen : null;
    }
}
