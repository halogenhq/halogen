<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Product;
use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;

/** @extends PageAction<NoInput> */
final class ReorderLowStock extends PageAction
{
    public function ability(): string
    {
        return 'archiveSoldOut';
    }

    public function abilityModel(): string
    {
        return Product::class;
    }

    public function handle(Input $input): ActionResult
    {
        return ActionResult::success('Done');
    }
}
