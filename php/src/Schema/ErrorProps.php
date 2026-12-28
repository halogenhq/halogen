<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ErrorProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    public function __construct(
        public SharedProps $sharedProps,
        public PageError $error,
        public ErrorDenial|Absent $denial = Absent::Property,
        public string|Absent $description = Absent::Property,
        public string|Absent $requestId = Absent::Property,
    ) {}
}
