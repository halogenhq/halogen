<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Illuminate\Database\Eloquent\Collection;

/** @extends BulkCollectionAction<Order, NoInput> */
final class PrintLabels extends BulkCollectionAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->openable();
    }

    /** @param Collection<int, Order> $records */
    public function handle(Collection $records): ActionResult
    {
        return ActionResult::download(response()->streamDownload(fn () => print "%PDF-1.4\n{$records->implode('reference', ',')}", 'labels.pdf'));
    }
}
