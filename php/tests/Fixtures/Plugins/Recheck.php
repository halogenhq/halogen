<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Plugins;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Tests\Fixtures\Workshop\Repair;

/** @extends Action<Repair, Input> */
final class Recheck extends Action
{
    public function __construct(private readonly Redirects $plugin) {}

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action;
    }

    public function handle(Repair $record): null
    {
        $record->update(['notes' => "Checked by {$this->plugin->id()}"]);

        return null;
    }
}
