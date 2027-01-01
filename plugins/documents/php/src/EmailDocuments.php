<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Action\ActionChange;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Action\Skip;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * Emails the documents of a selection, `email-selected-invoice`, each to its own record's address. A record without one is
 * skipped.
 *
 * @template TModel of Model
 *
 * @extends BulkAction<TModel, KeyInput>
 */
abstract class EmailDocuments extends BulkAction
{
    /** @use ActsOnDocument<TModel> */
    use ActsOnDocument;

    public function ability(): string
    {
        return $this->document()->changesAbility();
    }

    public function definition(Definition $action): Definition
    {
        $document = $this->document()->defined();
        if ($document->mail === null || $document->recipient === null) {
            throw new LogicException("{$this->document} is emailed to a selection, and has no ".($document->mail === null ? 'mailUsing().' : 'recipientUsing().'));
        }
        $action->name("email-selected-{$this->document()->id()}")
            ->label($document->emailLabel ?? __('Send by email'))
            ->icon(Icon::Mail)
            ->requiresConfirmation()
            ->modalDescription(__('Each one goes to the address of its own record.'))
            ->withoutDatabaseTransactions()
            ->deselectRecordsAfterCompletion();
        if ($document->isQueued) {
            $action->queued();
        }

        return self::askKey($action, $document);
    }

    /** @param TModel $record */
    public function handle(Model $record, KeyInput|NoInput $input): void
    {
        $recipient = $this->document()->defined()->recipient;
        $address = trim(($recipient === null ? null : $recipient($record)) ?? '');
        if ($address === '') {
            throw new Skip(__('no email address'));
        }
        $this->email($record, $input instanceof KeyInput ? $input->key : '', $address);
        $this->changed(ActionChange::make('recipient', __('Email address'), null, $address));
    }
}
