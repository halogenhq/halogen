<?php

declare(strict_types=1);

namespace Halogen\Security;

/** @internal */
final class Origin
{
    public static function of(mixed $url): ?string
    {
        $parts = is_string($url) ? parse_url($url) : false;
        if (! is_array($parts) || ! isset($parts['host'])) {
            return null;
        }

        return (isset($parts['scheme']) ? "{$parts['scheme']}://" : '').$parts['host'].(isset($parts['port']) ? ":{$parts['port']}" : '');
    }
}
