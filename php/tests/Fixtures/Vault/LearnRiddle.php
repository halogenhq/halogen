<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Vault;

use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Illuminate\Support\Facades\Auth;

/** @extends PageAction<Input> */
final class LearnRiddle extends PageAction
{
    public function ability(): string
    {
        return 'open-vault';
    }

    public function handle(Input $input): ?ActionResult
    {
        Keeper::query()->whereKey(Auth::id())->update(['riddle' => 'wolf']);

        return null;
    }
}
