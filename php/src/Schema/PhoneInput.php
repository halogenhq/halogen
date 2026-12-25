<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class PhoneInput extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'PhoneInput'];

    protected const array SPREADS = ['fieldBase'];

    /** @param  list<string>|Absent  $countries */
    public function __construct(
        public FieldBase $fieldBase,
        public Autocomplete|Absent $autocomplete = Absent::Property,
        public array|Absent $countries = Absent::Property,
        public string|Absent $defaultCountry = Absent::Property,
        public PhoneFormat|Absent $format = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
    ) {}
}
