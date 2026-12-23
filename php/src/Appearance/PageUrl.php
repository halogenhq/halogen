<?php

declare(strict_types=1);

namespace Halogen\Appearance;

use InvalidArgumentException;

/**
 * The URL of an image or a stylesheet that every page of the panel loads.
 *
 * @internal
 */
final class PageUrl
{
    /** A path of the host's, which leads to the same file from each page, or a web URL, such as `asset()` gives. */
    public static function check(string $url): string
    {
        return preg_match('~^(?:/(?![/\\\\])|https?://[^/?#\s])[^\s\x00-\x1f]*$~Di', $url) === 1
            ? $url
            : throw new InvalidArgumentException("[{$url}] is no URL that each page of the panel can load: give a path such as `/logo.svg`, or an http or https URL.");
    }
}
