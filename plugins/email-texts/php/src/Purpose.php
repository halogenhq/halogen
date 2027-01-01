<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

/**
 * What an email is composed for.
 *
 * @internal
 */
enum Purpose
{
    case Send;
    /** Marks the subject. */
    case Test;
    /** Leaves the places of the subject and the body for the browser to fill. */
    case Preview;
}
