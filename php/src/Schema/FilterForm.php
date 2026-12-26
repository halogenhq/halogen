<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FilterForm extends WireObject
{
    /**
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>  $optionLabels
     * @param  Map<mixed>  $values
     */
    public function __construct(
        public Map $optionLabels,
        public Map $values,
    ) {}
}
