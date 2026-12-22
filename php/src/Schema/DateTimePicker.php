<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class DateTimePicker extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'DateTimePicker'];

    protected const array SPREADS = ['fieldBase'];

    /** @param  list<string>|Absent  $disabledDates */
    public function __construct(
        public FieldBase $fieldBase,
        public string $inputWidth,
        public string|Absent $defaultFocusedDate = Absent::Property,
        public array|Absent $disabledDates = Absent::Property,
        public int|Absent $firstDayOfWeek = Absent::Property,
        public int|Absent $hoursStep = Absent::Property,
        public string|Absent $maxDate = Absent::Property,
        public string|Absent $minDate = Absent::Property,
        public int|Absent $minutesStep = Absent::Property,
        public bool|Absent $native = Absent::Property,
        public CustomIcon|Icon|Absent $prefixIcon = Absent::Property,
        public int|Absent $secondsStep = Absent::Property,
        public CustomIcon|Icon|Absent $suffixIcon = Absent::Property,
        public string|Absent $timezone = Absent::Property,
        public bool|Absent $withoutClosingOnDateSelection = Absent::Property,
        public bool|Absent $withoutSeconds = Absent::Property,
        public bool|Absent $withoutTime = Absent::Property,
        public bool|Absent $withoutTimezone = Absent::Property,
    ) {}
}
