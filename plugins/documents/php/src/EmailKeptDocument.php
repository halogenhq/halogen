<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Halogen\UserNames;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Throwable;

/**
 * Emails a kept document again, that version of it, with the application's own words.
 *
 * @extends Action<KeptDocument, EmailInput>
 */
final class EmailKeptDocument extends Action
{
    public function __construct(private readonly Documents $plugin, private readonly KeptDocuments $kept) {}

    public function ability(): string
    {
        return 'email';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Send by email'))
            ->icon(Icon::Mail)
            ->withoutDatabaseTransactions()
            ->visibleUsing(fn (KeptDocument $document): bool => $this->plugin->document($document->document)?->defined()->mail !== null)
            ->schema(EmailInput::class, fn (Columns $input): array => [TextInput::make($input->to)->label(__('Email address'))->email()->required()->maxLength(255)])
            ->fillUsing(fn (KeptDocument $document): EmailInput => new EmailInput(to: $document->lastSend->recipient ?? ''));
    }

    public function handle(KeptDocument $keptDocument, EmailInput $input): ActionResult
    {
        /** @var Document<Model>|null $document */
        $document = $this->plugin->document($keptDocument->document);
        $record = $keptDocument->record;
        if ($document === null || $record === null) {
            return ActionResult::danger(__('The record no longer exists.'));
        }
        $user = Auth::user();
        try {
            $this->kept->send($document, $record, $keptDocument, $input->to, $user === null ? null : app(UserNames::class)->of($user));
        } catch (Throwable $failure) {
            report($failure);

            return ActionResult::danger(__("The email couldn't be sent. Try again, or tell an administrator."));
        }
        $this->changed(ActionChange::make('recipient', __('Email address'), null, $input->to));

        return ActionResult::success(__('The email is on its way.'));
    }
}
