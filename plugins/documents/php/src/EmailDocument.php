<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use LogicException;
use Throwable;

/**
 * Emails a record's document, `email-invoice`, to the address that its dialog opens with or another.
 *
 * @template TModel of Model
 *
 * @extends Action<TModel, EmailInput>
 */
abstract class EmailDocument extends Action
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
        if ($document->mail === null) {
            throw new LogicException("{$this->document} is emailed, and has no mailUsing().");
        }

        return $action->name("email-{$this->document()->id()}")
            ->label($document->emailLabel ?? __('Send by email'))
            ->icon(Icon::Mail)
            ->withoutDatabaseTransactions()
            ->schema(EmailInput::class, fn (Columns $input): array => [
                ...($document->keys === null ? [] : [self::keyField($input->key, $document)]),
                self::emailField($input->to),
            ])
            ->fillUsing(fn (Model $record): EmailInput => new EmailInput($document->firstKey(), $document->recipient === null ? '' : ($document->recipient)($record) ?? ''));
    }

    /** @param TModel $record */
    public function handle(Model $record, EmailInput $input): ActionResult
    {
        try {
            $this->email($record, $input->key, $input->to);
        } catch (Throwable $failure) {
            report($failure);

            return ActionResult::danger(__("The email couldn't be sent. Try again, or tell an administrator."));
        }
        $this->changed(ActionChange::make('recipient', __('Email address'), null, $input->to));

        return ActionResult::success(__('The email is on its way.'));
    }
}
