<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class KeyValue extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'KeyValue'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(
        public FieldBase $fieldBase,
        public string|Absent $keyLabel = Absent::Property,
        public string|Absent $keyPlaceholder = Absent::Property,
        public bool|Absent $reorderable = Absent::Property,
        public string|Absent $valueLabel = Absent::Property,
        public string|Absent $valuePlaceholder = Absent::Property,
        public bool|Absent $withoutAdding = Absent::Property,
        public bool|Absent $withoutDeleting = Absent::Property,
        public bool|Absent $withoutEditingKeys = Absent::Property,
        public bool|Absent $withoutEditingValues = Absent::Property,
        public bool|Absent $withoutReorderingButtons = Absent::Property,
    ) {}
}
