<?php

declare(strict_types=1);

namespace Halogen\Discussions;

/** Why a message tells a user. */
enum DiscussionReason: string
{
    case Mention = 'mention';

    /** A reply in a thread that they wrote in. */
    case Reply = 'reply';
}
