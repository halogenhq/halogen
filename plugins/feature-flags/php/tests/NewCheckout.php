<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags\Tests;

/** A flag that the application defines as a class. */
final class NewCheckout
{
    public function resolve(Member $member): bool
    {
        return true;
    }
}
