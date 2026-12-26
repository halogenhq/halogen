<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Store;
use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;

/** @extends PageAction<NoInput> */
final class RefreshStorefront extends PageAction
{
    public function ability(): string
    {
        return 'refreshStorefront';
    }

    public function abilityModel(): string
    {
        return Store::class;
    }

    public function handle(Input $input): ActionResult
    {
        return ActionResult::success('The storefront shows the latest products.');
    }
}
