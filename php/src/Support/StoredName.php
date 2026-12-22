<?php

declare(strict_types=1);

namespace Halogen\Support;

/**
 * Names and keys as Laravel's string columns hold them, in 255 characters.
 *
 * @internal
 */
final class StoredName
{
    public static function of(string $name): string
    {
        return mb_strlen($name, 'UTF-8') <= 255
            ? $name
            : mb_substr($name, 0, 190, 'UTF-8').'.'.hash('sha256', $name);
    }

    public static function key(string $name, string ...$parts): string
    {
        return $name.':'.hash('sha256', implode("\0", $parts));
    }
}
