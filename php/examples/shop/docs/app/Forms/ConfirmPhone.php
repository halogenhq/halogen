<?php

declare(strict_types=1);

namespace Docs\Forms;

// #region forms/text-input/one-time-code-input-1
use App\Models\Customer;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\OneTimeCodeInput;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Support\Facades\Cache;
use Illuminate\Validation\ValidationException;

/** @extends Action<Customer, ConfirmPhoneInput> */
final class ConfirmPhone extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(ConfirmPhoneInput::class, fn (Columns $input): array => [
            OneTimeCodeInput::make($input->code)->label('Code')->required(),
        ])->rateLimit(Limit::perMinute(5));
    }

    public function handle(Customer $customer, ConfirmPhoneInput $input): ActionResult
    {
        if (Cache::get("phone-code.{$customer->id}") !== $input->code) {
            throw ValidationException::withMessages(['code' => "This isn't the code that we sent."]);
        }
        Cache::forget("phone-code.{$customer->id}");

        return ActionResult::success('Phone number confirmed.');
    }
}
// #endregion forms/text-input/one-time-code-input-1
