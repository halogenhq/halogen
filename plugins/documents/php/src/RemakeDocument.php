<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use LogicException;
use Throwable;

/**
 * Makes another version of a record's kept document, `remake-invoice`, and leaves the older ones on the Documents page.
 *
 * @template TModel of Model
 *
 * @extends Action<TModel, KeyInput>
 */
abstract class RemakeDocument extends Action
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
        if (! $document->isKept) {
            throw new LogicException("{$this->document} keeps no file, and each opening makes it again: call kept(), or leave ".static::class.' out.');
        }
        $action->name("remake-{$this->document()->id()}")
            ->label($document->remakeLabel ?? __('Make again'))
            ->icon(Icon::RefreshCw)
            ->withoutDatabaseTransactions()
            ->requiresConfirmation()
            ->modalDescription(__('It is made from the record as it is, and opens from then on. The older file stays.'));
        if ($document->keys !== null) {
            $action->fillUsing(fn (): KeyInput => new KeyInput($document->firstKey()));
        }

        return self::askKey($action, $document);
    }

    /** @param TModel $record */
    public function handle(Model $record, KeyInput|NoInput $input): ActionResult
    {
        try {
            $this->kept->remake($this->document, $record, $input instanceof KeyInput ? $input->key : '', self::userName());
        } catch (Throwable $failure) {
            return self::notMade($failure);
        }

        return ActionResult::success(__('The document is made again.'));
    }
}
