<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum NotificationsPosition: string
{
    case TopStart = 'top-start';
    case TopCenter = 'top-center';
    case TopEnd = 'top-end';
    case BottomStart = 'bottom-start';
    case BottomCenter = 'bottom-center';
    case BottomEnd = 'bottom-end';
}
