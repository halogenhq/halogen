<?php

declare(strict_types=1);

namespace Docs\BulkActions;

// #region actions/bulk-actions/4
use App\Mail\Announcement;
use App\Models\Customer;
use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Mail;

/** @extends BulkCollectionAction<Customer, Message> */
final class EmailCustomers extends BulkCollectionAction
{
    protected string $model = Customer::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Email')->icon(Icon::Mail)->schema(Message::class, fn (Columns $input): array => [
            TextInput::make($input->subject)->required()->maxLength(150),
            Textarea::make($input->text)->required(),
        ]);
    }

    public function handle(Collection $records, Input $input): ActionResult
    {
        Mail::to(Auth::user())
            ->bcc($records)
            ->queue(new Announcement($input->subject, $input->text));

        return ActionResult::success("Customers queued for delivery: {$records->count()}.");
    }
}
// #endregion actions/bulk-actions/4
