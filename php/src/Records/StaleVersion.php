<?php

declare(strict_types=1);

namespace Halogen\Records;

use Illuminate\Database\Eloquent\Model;
use RuntimeException;

/**
 * A record changed since the version that a program wrote over, so nothing was written.
 *
 * @internal
 */
final class StaleVersion extends RuntimeException
{
    public function __construct(public readonly Exposed $at, public readonly Model $record)
    {
        parent::__construct('The record changed since the version that was sent.');
    }
}
