<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Closure;
use Inertia\HasLiveUpdates;
use Inertia\Rescuable;
use Inertia\SupportsLiveUpdates;

/**
 * Data that comes with the page, which shows without it where it fails.
 *
 * @internal
 */
final class EagerProp implements Rescuable, SupportsLiveUpdates
{
    use HasLiveUpdates;

    /** @param Closure(): mixed $data */
    public function __construct(private readonly Closure $data) {}

    public function __invoke(): mixed
    {
        return ($this->data)();
    }

    public function shouldRescue(): bool
    {
        return true;
    }
}
