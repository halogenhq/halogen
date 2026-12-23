<?php

declare(strict_types=1);

namespace Docs\Forms\Submitting;

use App\Models\Customer;
use Docs\Forms\ConfirmPhoneInput;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\OneTimeCodeInput;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Cache;
use Illuminate\Validation\ValidationException;

/** @extends Action<Customer, ConfirmPhoneInput> */
final class ConfirmPhone extends Action
{
    protected string $model = Customer::class;

    public function ability(): string
    {
        return 'update';
    }

    // #region forms/text-input/one-time-code-input-3
    public function definition(Definition $action): Definition
    {
        return $action->schema(ConfirmPhoneInput::class, fn (Columns $input): array => [
            OneTimeCodeInput::make($input->code)->required()->submitOnCompletion(),
        ]);
    }
    // #endregion forms/text-input/one-time-code-input-3

    public function handle(Model $record, Input $input): ActionResult
    {
        if (Cache::get("phone-code.{$record->id}") !== $input->code) {
            throw ValidationException::withMessages(['code' => "This isn't the code that we sent."]);
        }
        Cache::forget("phone-code.{$record->id}");

        return ActionResult::success('Phone number confirmed.');
    }
}
