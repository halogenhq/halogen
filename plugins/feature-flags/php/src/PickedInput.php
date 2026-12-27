<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Action\Input;

/** The record to turn a flag on or off for, as `Holders` names it. */
final readonly class PickedInput implements Input
{
    public function __construct(public string $holder = '') {}
}
