<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Closure;
use Inertia\Rescuable;

/**
 * Data that comes with the page, which shows without it where it fails.
 *
 * @internal
 */
final readonly class EagerProp implements Rescuable
{
    /** @param Closure(): mixed $data */
    public function __construct(private Closure $data) {}

    public function __invoke(): mixed
    {
        return ($this->data)();
    }

    public function shouldRescue(): bool
    {
        return true;
    }
}
