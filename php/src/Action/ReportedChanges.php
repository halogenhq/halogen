<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Illuminate\Container\Attributes\Scoped;
use LogicException;

/**
 * What the action that runs on a record reports with `changed()`.
 *
 * @internal
 */
#[Scoped]
final class ReportedChanges
{
    /** @var list<ActionChange>|null Null where no action runs on one record. */
    private ?array $reported = null;

    /**
     * @template TResult
     *
     * @param  Closure(): TResult  $handle
     * @return array{TResult, list<ActionChange>}
     */
    public function during(Closure $handle): array
    {
        $outer = $this->reported;
        $this->reported = [];
        try {
            $result = $handle();

            return [$result, $this->reported ?? []];
        } finally {
            $this->reported = $outer;
        }
    }

    public function add(ActionChange $change): void
    {
        if ($this->reported === null) {
            throw new LogicException('changed() reports what an action changed of the record that it runs on, and nothing runs on one record here.');
        }
        $this->reported[] = $change;
    }
}
