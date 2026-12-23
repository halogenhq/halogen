<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/placing-actions/5
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Auth;

/** @extends PageAction<ChangeMyNameInput> */
final class ChangeMyName extends PageAction
{
    public function ability(): string
    {
        return 'view-panel';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::UserPen)->schema(ChangeMyNameInput::class, fn (Columns $input): array => [
            TextInput::make($input->name)->required()->maxLength(255),
        ]);
    }

    public function handle(Input $input): ActionResult
    {
        Auth::user()?->forceFill(['name' => $input->name])->save();

        return ActionResult::success('Your name is changed.');
    }
}
// #endregion actions/placing-actions/5
