<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\Infolist;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Binder> */
final class Inspect extends Action
{
    protected string $model = Binder::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->content(fn (Columns $binder): Infolist => Infolist::make([FileEntry::make($binder->label)->disk('local')]));
    }

    public function handle(Model $record, Input $input): ?ActionResult
    {
        return null;
    }
}
