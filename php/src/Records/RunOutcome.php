<?php

declare(strict_types=1);

namespace Halogen\Records;

use Halogen\Schema\Outcome;

/** What a run did with one record. */
final readonly class RunOutcome
{
    /**
     * @internal
     *
     * @param  string  $key  Its route key.
     * @param  string|null  $reason  Why the run left the record out, where it said so.
     */
    public function __construct(public string $key, public Outcome $outcome, public ?string $reason) {}
}
