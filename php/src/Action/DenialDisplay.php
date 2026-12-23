<?php

declare(strict_types=1);

namespace Halogen\Action;

/** @internal */
enum DenialDisplay
{
    case Hidden;
    case Tooltip;
    case Notification;
}
