<?php

declare(strict_types=1);

namespace Halogen\Records;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Schema\ActionRunResult;
use Illuminate\Validation\ValidationException;

/**
 * A run of an action that the token, the policy and the records allow, and that hasn't started.
 *
 * @internal
 */
final readonly class ReadyRun
{
    /**
     * @param  list<string>  $keys  Those of the records that it runs on.
     * @param  array<string>  $versions  By key.
     * @param  Closure(): mixed  $check
     * @param  Closure(): (ActionRunResult|string)  $run
     */
    public function __construct(public BoundAction $action, public array $keys, public array $versions, private Closure $check, private Closure $run) {}

    /**
     * Checks the input as the run would.
     *
     * @throws ValidationException Under `input`.
     */
    public function check(): void
    {
        Invalid::under('input', $this->check);
    }

    /**
     * @return ActionRunResult|string The ID of the run that the queue took.
     *
     * @throws StaleVersion
     * @throws ValidationException Under `input`.
     */
    public function run(): ActionRunResult|string
    {
        return ($this->run)();
    }
}
