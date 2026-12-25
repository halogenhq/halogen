<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CustomField extends WireObject implements Component
{
    protected const array TAGS = ['custom' => 'field'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(
        public FieldBase $fieldBase,
        public string $component,
        public mixed $props,
        public CustomFieldUpload|Absent $upload = Absent::Property,
    ) {}
}
