<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreensShowProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    public function __construct(
        public SharedProps $sharedProps,
        public ScreenView $view,
        public SavedScreen|Absent $saved = Absent::Property,
        public ScreenSource|Absent $source = Absent::Property,
    ) {}
}
