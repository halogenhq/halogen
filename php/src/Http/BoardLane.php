<?php

declare(strict_types=1);

namespace Halogen\Http;

/**
 * A column of a board or a row of a planner: a value, or null for the records without one, and the title of the related record
 * that it is the key of.
 *
 * @internal
 */
final readonly class BoardLane
{
    public function __construct(public ?string $value, public ?string $label = null) {}

    /** The key of its limit in the query string. */
    public function key(): string
    {
        return $this->value ?? '';
    }
}
