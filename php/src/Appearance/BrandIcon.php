<?php

declare(strict_types=1);

namespace Halogen\Appearance;

/**
 * The tab's icon of a panel that sets none: the sidebar's mark of the brand name, whose initials core's `initials` gives.
 *
 * @internal
 */
final class BrandIcon
{
    public static function url(string $brandName): string
    {
        return 'data:image/svg+xml;base64,'.base64_encode(self::svg($brandName));
    }

    private static function svg(string $brandName): string
    {
        $words = array_slice(preg_split('/\s+/u', $brandName, flags: PREG_SPLIT_NO_EMPTY) ?: [], 0, 2);
        $initials = implode(array_map(fn (string $word): string => mb_strtoupper(mb_substr($word, 0, 1)), $words));

        return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="8" fill="#151713"/><text x="16" y="16" dy=".35em" fill="#ffffff" font-family="ui-sans-serif,system-ui,sans-serif" font-size="16" font-weight="600" text-anchor="middle">'.htmlspecialchars($initials, ENT_XML1).'</text></svg>';
    }
}
