<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\UserNames;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use LogicException;
use Throwable;

/**
 * What the actions of a document share. An application's own class names the document:
 *
 *     /** @extends OpenDocument<Order> *\/
 *     final class OpenInvoice extends OpenDocument
 *     {
 *         protected string $document = Invoice::class;
 *     }
 *
 * @internal
 *
 * @template TModel of Model
 */
trait ActsOnDocument
{
    /** @var class-string<Document<TModel>> */
    protected string $document;

    public function __construct(protected readonly KeptDocuments $kept) {}

    /** @return Document<TModel> */
    private function document(): Document
    {
        return isset($this->document) ? app($this->document) : throw new LogicException(static::class.' names no document: give it a `protected string $document`, such as `Invoice::class`.');
    }

    /**
     * Has the modal ask for the key, for a document that has keys.
     *
     * @param  Definition<TModel, KeyInput>  $action
     * @param  DocumentDefinition<TModel>  $document
     * @return Definition<TModel, KeyInput>
     */
    private static function askKey(Definition $action, DocumentDefinition $document): Definition
    {
        return $document->keys === null ? $action : $action->schema(KeyInput::class, fn (Columns $input): array => [self::keyField($input->key, $document)]);
    }

    /**
     * The keys are read as the modal opens, and not for each page that offers the action.
     *
     * @param  Column<covariant KeyInput|EmailInput, string>  $column
     * @param  DocumentDefinition<TModel>  $document
     */
    private static function keyField(Column $column, DocumentDefinition $document): Select
    {
        $keys = $document->keys ?? fn (): array => [];

        return Select::make($column)
            ->label($document->keysLabel ?? __('Document'))
            ->required()
            ->searchResultsUsing(fn (string $search): array => array_slice(array_filter($keys(), fn (string $label): bool => $search === '' || mb_stripos($label, $search) !== false), 0, 50, preserve_keys: true))
            ->optionLabelsUsing(fn (array $values): array => array_filter($keys(), fn (int|string $key): bool => in_array((string) $key, $values, true), ARRAY_FILTER_USE_KEY));
    }

    /** @param Column<covariant EmailInput, string> $column */
    private static function emailField(Column $column): TextInput
    {
        return TextInput::make($column)->label(__('Email address'))->email()->required()->maxLength(255);
    }

    private static function userName(): ?string
    {
        $user = Auth::user();

        return $user === null ? null : app(UserNames::class)->of($user);
    }

    /**
     * The document's file: the kept one, or one made from the record as it is.
     *
     * @param  TModel  $record
     */
    private function file(Model $record, string $key): PrintedDocument
    {
        if (! $this->document()->defined()->isKept) {
            return $this->kept->printed($this->document, $record, $key);
        }
        $kept = $this->kept->keep($this->document, $record, $key, self::userName());

        return new PrintedDocument($kept->name, $kept->contents());
    }

    /** @param TModel $record */
    private function email(Model $record, string $key, string $recipient): void
    {
        $kept = $this->kept->keep($this->document, $record, $key, self::userName());
        $this->kept->send($this->document(), $record, $kept, $recipient, self::userName());
    }

    /** A browser that can't print is the operator's to mend, and the user's page stays as it is. */
    private static function notMade(Throwable $failure): ActionResult
    {
        report($failure);

        return ActionResult::danger(__("The document couldn't be opened. Try again, or tell an administrator."));
    }

    private static function download(PrintedDocument $file): ActionResult
    {
        return ActionResult::download(response()->streamDownload(function () use ($file): void {
            echo $file->contents;
        }, $file->name, ['Content-Type' => 'application/pdf']));
    }
}
