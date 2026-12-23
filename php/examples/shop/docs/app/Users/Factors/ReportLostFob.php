<?php

declare(strict_types=1);

namespace Docs\Users\Factors;

// #region users-and-access/mfa/provider-action
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Http;

/** @extends PageAction<Input> */
final class ReportLostFob extends PageAction
{
    public function ability(): string
    {
        return 'report-lost-fob';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresConfirmation();
    }

    public function handle(Input $input): ActionResult
    {
        Http::asForm()->throw()->post('https://fobs.example.com/replace', ['user' => Auth::user()?->email]);

        return ActionResult::success('A new fob is on its way.');
    }
}
// #endregion users-and-access/mfa/provider-action
