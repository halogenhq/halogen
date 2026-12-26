<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\Infolist;

/** @extends Action<Binder> */
final class Inspect extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->content(fn (Columns $binder): Infolist => Infolist::make([FileEntry::make($binder->label)->disk('local')]));
    }

    public function handle(Binder $record): null
    {
        return null;
    }
}
