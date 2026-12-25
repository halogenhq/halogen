<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TextEntry extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'TextEntry'];

    protected const array SPREADS = ['entryBase', 'textFormat'];

    /** @param list<ValueIcon>|Absent $icons */
    public function __construct(
        public EntryBase $entryBase,
        public TextFormat $textFormat = new TextFormat,
        public Color|CustomColor|Absent $iconColor = Absent::Property,
        public IconPosition|Absent $iconPosition = Absent::Property,
        public array|Absent $icons = Absent::Property,
    ) {}
}
