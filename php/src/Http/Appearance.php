<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Appearance\Look;
use Halogen\Schema\ThemeMode;
use Illuminate\Http\Request;

/**
 * The theme that the page paints first, before the bundle runs.
 *
 * @internal
 */
final readonly class Appearance
{
    public const string COOKIE = 'appearance';

    // The system's scheme as the bundle wrote it, for a browser that sends no client hint.
    public const string SCHEME_COOKIE = 'prefers_color_scheme';

    public const string HINT = 'Sec-CH-Prefers-Color-Scheme';

    public ThemeMode $mode;

    public bool $isDark;

    public function __construct(Request $request, Look $look)
    {
        // A user may have chosen before the panel took the choice away.
        $chosen = $look->isModeFixed ? null : $request->cookie(self::COOKIE);
        $this->mode = (is_string($chosen) ? ThemeMode::tryFrom($chosen) : null) ?? $look->mode;
        $scheme = $request->header(self::HINT) ?? $request->cookie(self::SCHEME_COOKIE);
        $this->isDark = match ($this->mode) {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => is_string($scheme) && trim($scheme, '"') === 'dark',
        };
    }
}
