<?php

declare(strict_types=1);

namespace Halogen\Records;

use Closure;
use Halogen\Notification;

/**
 * The toast of a run that can be taken back, for a caller that shows one.
 *
 * @internal
 */
final class ShownRun
{
    public private(set) ?Notification $toast = null;

    /** The name of the toast's action that takes the run back. */
    public private(set) ?string $undo = null;

    /** @param Closure(): (Notification|null) $offer Gives the toast an action that takes the run back, where the user may. */
    public static function of(?Notification $toast, Closure $offer): self
    {
        $shown = new self;
        $shown->offer($toast, $offer);

        return $shown;
    }

    /** @param Closure(): (Notification|null) $offer */
    public function offer(?Notification $toast, Closure $offer): void
    {
        $had = $toast?->actionNames() ?? [];
        $offered = $offer();
        $added = array_values(array_diff($offered?->actionNames() ?? [], $had))[0] ?? null;
        if ($added !== null) {
            [$this->toast, $this->undo] = [$offered, $added];
        }
    }
}
