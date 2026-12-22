<?php

declare(strict_types=1);

namespace Halogen\Support;

use InvalidArgumentException;

/** @internal */
final class AbilityName
{
    public static function of(string $owner, string $method): string
    {
        $problem = match (true) {
            $owner === '' => 'no owner',
            $method === '' => 'no method',
            preg_match('/^[A-Za-z][A-Za-z0-9_]*$/D', $owner) !== 1 => "the owner isn't an identifier",
            preg_match('/^[a-z][a-z0-9_]*$/D', $method) !== 1 => "the method isn't in snake case",
            default => null,
        };

        return $problem === null
            ? "{$owner}::{$method}"
            : throw new InvalidArgumentException("[{$owner}::{$method}] names no ability: {$problem}.");
    }
}
