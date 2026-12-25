<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FormActionResult extends WireObject
{
    protected const array SPREADS = ['formStatePatch'];

    public function __construct(
        public FormStatePatch $formStatePatch = new FormStatePatch,
        public Notification|Absent $notification = Absent::Property,
        public string|Absent $redirect = Absent::Property,
    ) {}
}
