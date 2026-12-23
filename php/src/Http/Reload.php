<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Schema\PageComponent;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Inertia\Support\Header;

/**
 * Which props of a page the request asks for, so that a reload of the bell doesn't draw the form. Inertia skips a closure by
 * itself, and this is for the props that are there or not by their value.
 *
 * @internal
 */
final class Reload
{
    /** @param string ...$props The props' names, or a pattern such as `widget:*`. */
    public static function asks(Request $request, PageComponent $page, string ...$props): bool
    {
        if ($request->header(Header::PARTIAL_COMPONENT) !== $page->value) {
            return true;
        }
        [$only, $except] = [self::names($request, Header::PARTIAL_ONLY), self::names($request, Header::PARTIAL_EXCEPT)];

        return array_any($props, fn (string $prop): bool => ($only === [] || array_any($only, fn (string $name): bool => Str::is($prop, $name))) && ! in_array($prop, $except, true));
    }

    /** Whether it asks for nothing but what every page of the panel shares, such as the bell's count. */
    public static function isOfShared(Request $request, string $component): bool
    {
        $only = self::names($request, Header::PARTIAL_ONLY);

        return $only !== [] && $request->header(Header::PARTIAL_COMPONENT) === $component && array_diff($only, SharedPanel::RELOADED) === [];
    }

    /** @return list<string> The props whose parts it names too, as `lazyEntries.notes`. */
    private static function names(Request $request, string $header): array
    {
        $isExcept = $header === Header::PARTIAL_EXCEPT;
        $names = array_filter(explode(',', (string) $request->header($header)));

        return array_values(array_map(fn (string $name): string => $isExcept ? $name : Str::before($name, '.'), $names));
    }
}
