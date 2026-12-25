<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TextColumn extends WireObject implements BuiltinColumn
{
    protected const array TAGS = ['component' => 'TextColumn'];

    protected const array SPREADS = ['columnBase', 'textFormat'];

    /**
     * @param  list<ValueIcon>|Absent  $icons
     * @param  list<Summarizer>|Absent  $summarizers
     */
    public function __construct(
        public ColumnBase $columnBase,
        public TextFormat $textFormat = new TextFormat,
        public string|Absent $action = Absent::Property,
        public mixed $default = Absent::Property,
        public string|Absent $description = Absent::Property,
        public array|Absent $icons = Absent::Property,
        public bool|Absent $lazy = Absent::Property,
        public bool|Absent $openUrlInNewTab = Absent::Property,
        public string|Absent $placeholder = Absent::Property,
        public array|Absent $summarizers = Absent::Property,
        public string|Absent $tooltip = Absent::Property,
        public bool|Absent $withoutClick = Absent::Property,
    ) {}
}
