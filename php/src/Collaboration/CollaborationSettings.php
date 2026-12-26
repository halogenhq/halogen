<?php

declare(strict_types=1);

namespace Halogen\Collaboration;

use Halogen\Discussions\DiscussionReason;
use Halogen\Discussions\DiscussionSettings;

/**
 * The drafts and the discussions that a panel keeps.
 *
 * @internal
 */
final class CollaborationSettings
{
    public bool $keepsDrafts = false;

    /** How long a draft stays that nobody edits, in days. */
    public int $draftRetention = 30;

    public ?DiscussionSettings $discussions = null;

    /** @var list<DiscussionReason> */
    public array $discussionMail = [];
}
