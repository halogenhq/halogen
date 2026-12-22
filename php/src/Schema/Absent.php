<?php

declare(strict_types=1);

namespace Halogen\Schema;

// The value of a property that the wire leaves out, which `null` isn't.
enum Absent
{
    case Property;
}
