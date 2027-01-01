<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Schema\Conflict;
use Inertia\Inertia;
use RuntimeException;

/**
 * Another save changed the record since the page read it, so this one wrote nothing.
 *
 * @internal
 */
final class StaleRecord extends RuntimeException
{
    public function __construct(public readonly Conflict $conflict)
    {
        parent::__construct('The record changed since the page read it.');
    }

    /** Gives the page that sent the save what its form merges. */
    public function flash(): void
    {
        Inertia::flash('conflict', json_decode((string) json_encode($this->conflict, JSON_THROW_ON_ERROR), true));
    }
}
