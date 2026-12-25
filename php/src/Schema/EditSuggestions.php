<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class EditSuggestions extends WireObject implements ToolOutput
{
    /** @param  list<EditSuggestion>  $suggestions */
    public function __construct(
        public string $resource,
        public array $suggestions,
        public int|string|Absent $key = Absent::Property,
    ) {}
}
