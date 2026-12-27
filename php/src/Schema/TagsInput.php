<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TagsInput extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'TagsInput'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  list<SplitKey>|Absent  $splitKeys
     * @param  list<string>|Absent  $suggestions
     */
    public function __construct(
        public FieldBase $fieldBase,
        public Color|CustomColor|Absent $color = Absent::Property,
        public string|Absent $emptyMessage = Absent::Property,
        public int|Absent $maxItems = Absent::Property,
        public int|Absent $minItems = Absent::Property,
        public bool|Absent $reorderable = Absent::Property,
        public int|Absent $searchDebounce = Absent::Property,
        public bool|Absent $searchResults = Absent::Property,
        public string|Absent $separator = Absent::Property,
        public array|Absent $splitKeys = Absent::Property,
        public array|Absent $suggestions = Absent::Property,
        public string|Absent $tagPrefix = Absent::Property,
        public string|Absent $tagSuffix = Absent::Property,
        public bool|Absent $withoutNewTags = Absent::Property,
        public bool|Absent $withoutReorderingButtons = Absent::Property,
    ) {}
}
