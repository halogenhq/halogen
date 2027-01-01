<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\PanelPage;
use Halogen\Resource;

/** The jobs of a queued action ran, or its user cancelled it. It has no `QueuedActionStarted` when none of them began. */
final readonly class QueuedActionEnded
{
    /**
     * @param  string  $run  A ULID, which the run's `QueuedActionStarted` holds too.
     * @param  int|string|null  $tenant  The key of the one that the action ran under.
     * @param  class-string<Resource<*>>|null  $resource  Null for an action of a page or of the user menu.
     * @param  class-string<PanelPage>|null  $page
     * @param  int  $records  How many it was to run on, and 0 for an action on no record.
     * @param  int  $succeeded  How many of them it ran on, without those that it skipped or failed on.
     */
    public function __construct(
        public string $run,
        public string $panel,
        public int|string|null $tenant,
        public ?string $resource,
        public ?string $page,
        public string $action,
        public string $label,
        public int|string $actor,
        public int $records,
        public int $succeeded,
        public QueuedActionEnd $end,
    ) {}
}
