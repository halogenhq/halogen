<?php

declare(strict_types=1);

namespace Halogen\Http;

/**
 * How one record goes back to what it was before a run.
 *
 * @internal
 */
final readonly class Undo
{
    /**
     * @param  array<string, mixed>|null  $previous  The columns that the run changed, or null for a record that it deleted.
     * @param  string|null  $version  The record's after the run.
     */
    public function __construct(public int|string $key, public ?array $previous = null, public ?string $version = null) {}
}
