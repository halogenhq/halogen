<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Plugins;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Repair, Input> */
final class Recheck extends Action
{
    protected string $model = Repair::class;

    public function __construct(private readonly Redirects $plugin) {}

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action;
    }

    public function handle(Model $record, Input $input): ?ActionResult
    {
        $record->update(['notes' => "Checked by {$this->plugin->id()}"]);

        return null;
    }
}
