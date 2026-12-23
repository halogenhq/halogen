<?php

declare(strict_types=1);

namespace Halogen\Http;

use Inertia\Mergeable;
use Inertia\MergesProps;
use Inertia\OptionalProp;

/**
 * Values that the browser asks for, which join those that it has.
 *
 * @internal
 */
final class OptionalMerge extends OptionalProp implements Mergeable
{
    use MergesProps;

    public function __construct(callable $callback)
    {
        parent::__construct($callback);
        $this->merge = true;
    }
}
