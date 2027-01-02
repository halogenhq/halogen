<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Action\Definition;
use Halogen\Action\ExportAction;
use Halogen\Tests\Fixtures\Academy\Finish;
use Halogen\Tests\Fixtures\Academy\OpenSelected;
use Halogen\Tests\Fixtures\Academy\OutlinePage;
use Halogen\Tests\Fixtures\Academy\Rename;

/** A header of what a record's page can't run. */
final class FaultyOutlinePage extends OutlinePage
{
    public function headerActions(): array
    {
        return [OpenSelected::class, Finish::class, Finish::class, ExportAction::make(), Rename::using(fn (Definition $action): Definition => $action->name('close'))]; // @phpstan-ignore return.type
    }
}
