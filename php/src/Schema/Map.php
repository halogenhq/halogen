<?php

declare(strict_types=1);

namespace Halogen\Schema;

use JsonSerializable;

/**
 * An object whose keys are data, such as a record's or a column's. PHP writes an empty array as `[]`, and turns the key
 * `'12'` into an integer.
 *
 * @internal
 *
 * @template-covariant TValue
 */
final readonly class Map implements JsonSerializable
{
    /** @param array<TValue> $entries */
    public function __construct(public array $entries = []) {}

    public function jsonSerialize(): object
    {
        return (object) $this->entries;
    }
}
