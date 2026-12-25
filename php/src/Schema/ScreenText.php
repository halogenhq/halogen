<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenText extends WireObject implements ScreenPart
{
    protected const array TAGS = ['type' => 'text'];

    public function __construct(
        public string $text,
        public ScreenPartWidth|Absent $width = Absent::Property,
    ) {}
}
