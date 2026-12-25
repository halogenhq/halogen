<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RichEditorBlock extends WireObject
{
    public function __construct(
        public string $id,
        public string $label,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
    ) {}
}
