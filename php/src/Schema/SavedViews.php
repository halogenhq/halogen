<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SavedViews extends WireObject
{
    /** @param  list<SavedView>  $views */
    public function __construct(
        public bool $canShare,
        public array $views,
    ) {}
}
