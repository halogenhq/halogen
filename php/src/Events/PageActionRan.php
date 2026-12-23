<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\PanelPage;
use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;

/** An action of a page or of the user menu ran. What its modal took stays out, since it may hold a secret. */
final readonly class PageActionRan implements ShouldDispatchAfterCommit
{
    /** @param class-string<PanelPage>|null $page Null for the user menu's. */
    public function __construct(
        public string $panel,
        public ?string $page,
        public string $action,
        public int|string|null $actor,
    ) {}
}
