<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ConsentScope extends WireObject
{
    public function __construct(
        public bool $isGranted,
        public string $label,
        public AiScope $scope,
    ) {}
}
