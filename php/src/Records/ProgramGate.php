<?php

declare(strict_types=1);

namespace Halogen\Records;

use Halogen\Ai\ProgramOperation;
use Halogen\Http\ResourceAccess;
use Halogen\Tenancy\Subscription;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\Model;

/**
 * Lets a program do what its resource opens, its token grants, the tenant's subscription covers and the policy allows its user,
 * asked in that order. A closed operation is a 404, as one that isn't there.
 *
 * @internal
 */
final readonly class ProgramGate
{
    public function __construct(private ResourceAccess $access, private Subscription $subscription) {}

    /** What needs no record: that the resource opens the operation, the token grants it and the tenant paid for it. */
    public function open(Exposed $at, ProgramOperation $operation): void
    {
        abort_unless($at->access->opens($operation), 404);
        if (! $at->grants($operation)) {
            throw new InsufficientScope($at->neededScope($operation));
        }
        $this->subscription->authorize($at->resource);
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
        return $at->grants(ProgramOperation::View) && $this->subscription->opens($at->resource) && $this->access->allows($at->resource, ProgramOperation::View->ability($record !== null), $record);
    }
}
