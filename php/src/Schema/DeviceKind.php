<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
enum DeviceKind: string
{
    case Desktop = 'desktop';
    case Mobile = 'mobile';
}
