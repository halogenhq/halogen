<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Illuminate\Support\Str;
use SensitiveParameter;

/**
 * An opaque code or token. The tables keep its SHA-256 alone.
 *
 * @internal
 */
final class Secret
{
    private const int LENGTH = 64;

    public static function make(): string
    {
        return Str::random(self::LENGTH);
    }

    public static function hash(#[SensitiveParameter] string $secret): string
    {
        return hash('sha256', $secret);
    }

    /** Its length tells it from a personal access token. */
    public static function isOne(#[SensitiveParameter] string $secret): bool
    {
        return strlen($secret) === self::LENGTH && ctype_alnum($secret);
    }
}
