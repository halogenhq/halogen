<?php

declare(strict_types=1);

namespace Halogen\Support;

use Illuminate\Support\Arr;
use SensitiveParameter;

/** @internal */
final class KeyedHash
{
    /**
     * Under the application's key, so that whoever gets the hash can't check a guess at the contents. The oldest of its
     * keys, so that one from before the keys rotated still compares.
     */
    public static function of(#[SensitiveParameter] string $contents): string
    {
        $key = Arr::last(config()->array('app.previous_keys', []));

        return hash_hmac('sha256', $contents, is_string($key) ? $key : config()->string('app.key'));
    }
}
