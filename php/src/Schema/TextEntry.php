<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class TextEntry extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'TextEntry'];

    protected const array SPREADS = ['entryBase', 'textFormat'];

    public function __construct(
        public EntryBase $entryBase,
        public TextFormat $textFormat = new TextFormat,
        public Color|CustomColor|Absent $iconColor = Absent::Property,
        public IconPosition|Absent $iconPosition = Absent::Property,
    ) {}
}
