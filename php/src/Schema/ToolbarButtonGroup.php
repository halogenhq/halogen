<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolbarButtonGroup extends WireObject
{
    /** @param  list<RichEditorTool>  $tools */
    public function __construct(
        public string $label,
        public array $tools,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public bool|Absent $textualButtons = Absent::Property,
    ) {}
}
