<?php

declare(strict_types=1);

namespace Halogen\Operations;

/** How long a run took, such as `340 ms`, `12.3 s` or `3 min 12 s`. */
final class Took
{
    public static function of(int $milliseconds): string
    {
        $text = match (true) {
            $milliseconds < 1_000 => __(':count ms', ['count' => $milliseconds]),
            $milliseconds < 60_000 => __(':count s', ['count' => sprintf('%d.%d', intdiv($milliseconds, 1_000), intdiv($milliseconds, 100) % 10)]),
            default => __(':minutes min :seconds s', ['minutes' => intdiv($milliseconds, 60_000), 'seconds' => intdiv($milliseconds, 1_000) % 60]),
        };

        // A line breaks before a number alone, so that none parts a number from its unit.
        return (string) preg_replace('/ (?!\d)/', "\u{A0}", $text);
    }
}
