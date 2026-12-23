<?php

declare(strict_types=1);

namespace Halogen\Action;

/** @internal */
trait ReportsChanges
{
    /**
     * Reports what the run changed beyond the record's columns, such as a row of another table. The activity log and the
     * run's event hold it.
     */
    final protected function changed(ActionChange $change): void
    {
        app(ReportedChanges::class)->add($change);
    }
}
