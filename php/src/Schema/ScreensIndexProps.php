<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreensIndexProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    /** @param  list<SavedScreen>  $screens */
    public function __construct(
        public SharedProps $sharedProps,
        public array $screens,
    ) {}
}
