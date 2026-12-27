<?php

declare(strict_types=1);

namespace Halogen\Http;

use Illuminate\Database\Eloquent\Model;

/** @internal */
final readonly class CopiedRecord
{
    /** @param list<string> $left The labels of the repeaters whose items the user may not create. */
    public function __construct(public Model $record, public array $left) {}
}
