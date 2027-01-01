<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;

/** @extends Action<Order, NoInput> */
final class PrintLabel extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->downloads();
    }

    public function handle(Order $record): ActionResult
    {
        return ActionResult::download(response()->streamDownload(fn () => print "%PDF-1.4\n{$record->reference}", "Nhãn {$record->reference}.pdf"));
    }
}
