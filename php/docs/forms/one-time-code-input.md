# One-Time Code

Ask for a code one digit at a time and submit the form when the last box fills.

## Introduction

A one-time code input shows a box for each digit. Your team may type the digits or paste the whole code at once. If the browser offers to fill in the code, it fills in all the boxes.

Pass a text field to `OneTimeCodeInput::make`, so a code like `047219` keeps its first zero:

```php title="app/Admin/Actions/ConfirmPhone.php"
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
```

```php title="app/Admin/Actions/ConfirmPhoneInput.php" preview="A required Code field with six empty boxes."
use Halogen\Action\Input;

final readonly class ConfirmPhoneInput implements Input
{
    public function __construct(public string $code) {}
}
```

By default, a code must have exactly six digits. If you don't call `required`, your team may also leave the field empty.

Your action still needs to check that the code is the one you sent.

## Changing the number of digits

If you send eight digits, pass `8` to the `length` method. This changes the number of boxes and the number of digits that the server accepts:

```php title="app/Admin/Actions/ConfirmPhone.php" preview="An empty Code input of eight separate digit boxes, on a phone confirmation form."
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\OneTimeCodeInput;

public function definition(Definition $action): Definition
{
    return $action->schema(ConfirmPhoneInput::class, fn (Columns $input): array => [
        OneTimeCodeInput::make($input->code)->length(8),
    ]);
}
```

The length must be between 1 and 255. If you pass another number, the panel doesn't start.

## Submitting a complete code

By default, someone enters the code and then submits the form. If the code is the last thing you need, you may submit the form as soon as every box is filled using `submitOnCompletion`:

```php title="app/Admin/Actions/ConfirmPhone.php"
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\OneTimeCodeInput;

public function definition(Definition $action): Definition
{
    return $action->schema(ConfirmPhoneInput::class, fn (Columns $input): array => [
        OneTimeCodeInput::make($input->code)->required()->submitOnCompletion(),
    ]);
}
```

## Available methods

A one-time code input also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Field | `OneTimeCodeInput::make` | Ask for six digits as text. |
| Digits | `length` | Choose how many digits to show and check. |
| Submission | `submitOnCompletion` | Submit the form when the last box fills. |
