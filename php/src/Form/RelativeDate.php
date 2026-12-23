<?php

declare(strict_types=1);

namespace Halogen\Form;

/** What a picker's `afterDate()` and `beforeDate()` compare with, read as the form validates. */
enum RelativeDate: string
{
    /** Today in the picker's time zone: a value after it is on a later day. */
    case Today = 'today';

    /** This moment. A date alone is its midnight, so today's has passed. */
    case Now = 'now';
}
