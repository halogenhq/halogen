<?php

declare(strict_types=1);

namespace Halogen\Support;

/** @internal A whole number of the host's config, which holds text where it comes from the environment without a cast. */
final class ConfiguredNumber
{
    public static function of(string $key, int $default): int
    {
        $value = config($key);

        return is_numeric($value) ? (int) $value : $default;
    }
}
