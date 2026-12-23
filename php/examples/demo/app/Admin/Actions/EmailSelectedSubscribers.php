<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\Plural;
use App\Mail\MessageToReaders;
use App\Models\Subscriber;
use App\Models\User;
use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Mail;

/**
 * Writes one message to the selection. The readers are copied blind, so none sees another's address.
 *
 * @extends BulkCollectionAction<Subscriber, EmailSubscribersInput>
 */
final class EmailSelectedSubscribers extends BulkCollectionAction
{
    protected string $model = Subscriber::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Email'))
            ->pastLabel(__('Emailed'))
            ->schema(EmailSubscribersInput::class, fn (Columns $input): array => [
                TextInput::make($input->subject)->required()->maxLength(150),
                Textarea::make($input->message)->required()->rows(6),
            ])
            ->modalSubmitActionLabel(__('Send'))
            ->queued();
    }

    public function handle(Collection $records, Input $input): ActionResult
    {
        $editor = Auth::user();
        assert($editor instanceof User);
        Mail::to($editor)->bcc($records->pluck('email')->all())->queue((new MessageToReaders($input->subject, $input->message))->afterCommit());

        return ActionResult::success(Plural::of($records->count(), 'Emailed 1 reader.', 'Emailed :count readers.'));
    }
}
