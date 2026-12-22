<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum BroadcastEvent: string
{
    case RecordsChanged = 'RecordsChanged';
    case DiscussionChanged = 'DiscussionChanged';
    case HalogenNotification = 'halogen.notification';
    case HalogenQueuedRun = 'halogen.queued-run';
    case HalogenNavigationBadges = 'halogen.navigation-badges';
    case HalogenCollaboration = 'halogen.collaboration';
    case ClientFocus = 'client-focus';
    case ClientAwareness = 'client-awareness';
}
