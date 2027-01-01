<?php

declare(strict_types=1);

namespace Halogen\Events;

/** What came of a tool's call. */
enum AiToolOutcome: string
{
    /** It read or wrote, or its run goes on in the queue. */
    case Answered = 'answered';
    /** It waits for the user's yes, and wrote nothing. The call that follows it is an event of its own. */
    case Proposed = 'proposed';
    /** It was refused, such as for a record that the user may not read or a value that isn't valid. */
    case Refused = 'refused';
    /** It failed on an error of the server, which is reported. */
    case Failed = 'failed';
}
