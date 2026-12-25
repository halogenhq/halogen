<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SocialLoginProvider extends WireObject
{
    public function __construct(
        public string $label,
        public string $name,
        public string $url,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
    ) {}
}
