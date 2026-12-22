<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class EditSuggestion extends WireObject
{
    public function __construct(
        public string $field,
        public string $label,
        public mixed $value,
    ) {}
}
