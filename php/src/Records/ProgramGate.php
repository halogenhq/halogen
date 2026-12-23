<?php

declare(strict_types=1);

namespace Halogen\Records;

use Halogen\Ai\ProgramOperation;
use Halogen\Http\ResourceAccess;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\Model;

/**
 * Lets a program do what its resource opens, its token grants and the policy allows its user, asked in that order. A closed
 * operation is a 404, as one that isn't there.
 *
 * @internal
 */
final readonly class ProgramGate
{
    public function __construct(private ResourceAccess $access) {}

    /** What needs no record: that the resource opens the operation and the token grants it. */
    public function open(Exposed $at, ProgramOperation $operation): void
    {
        abort_unless($at->access->opens($operation), 404);
        if (! $at->grants($operation)) {
            throw new InsufficientScope($at->neededScope($operation));
        }
    }

    /** @throws AuthorizationException */
    public function authorize(Exposed $at, ProgramOperation $operation, ?Model $record = null): void
    {
        $this->open($at, $operation);
        $this->access->authorize($at->resource, $operation->ability($record !== null), $record);
    }

    /** Whether an answer may hold the record. */
    public function reads(Exposed $at, ?Model $record): bool
    {
        return $at->grants(ProgramOperation::View) && $this->access->allows($at->resource, ProgramOperation::View->ability($record !== null), $record);
    }
}
