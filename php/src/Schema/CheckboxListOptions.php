<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CheckboxListOptions extends WireObject
{
    /**
     * @param  list<string>|Absent  $disabledOptions
     * @param  list<OptionGroup>|Absent  $optionGroups
     * @param  list<SelectOption>|Absent  $options
     */
    public function __construct(
        public array|Absent $disabledOptions = Absent::Property,
        public array|Absent $optionGroups = Absent::Property,
        public array|Absent $options = Absent::Property,
    ) {}
}
