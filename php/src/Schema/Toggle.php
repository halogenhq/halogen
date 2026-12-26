<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Toggle extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Toggle'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(
        public FieldBase $fieldBase,
        public bool|Absent $accepted = Absent::Property,
        public bool|Absent $inline = Absent::Property,
        public Color|CustomColor|Absent $offColor = Absent::Property,
        public CustomIcon|Icon|Absent $offIcon = Absent::Property,
        public Color|CustomColor|Absent $onColor = Absent::Property,
        public CustomIcon|Icon|Absent $onIcon = Absent::Property,
    ) {}
}
