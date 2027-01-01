<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\PanelPage;
use Halogen\Resource;

/** The first job of a queued action began, once the panel let its user in again. What its modal took stays out, since it may hold a secret. */
final readonly class QueuedActionStarted
{
    /**
     * @param  string  $run  A ULID, which the run's `QueuedActionEnded` holds too.
     * @param  int|string|null  $tenant  The key of the one that the action runs under.
     * @param  class-string<Resource<*>>|null  $resource  Null for an action of a page or of the user menu.
     * @param  class-string<PanelPage>|null  $page
     * @param  int  $records  How many it runs on, and 0 for an action on no record.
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
    ) {}
}
