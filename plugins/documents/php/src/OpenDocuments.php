<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Throwable;

/**
 * Opens the documents of a selection in one file, `open-selected-invoice`, in the order of the list.
 *
 * @template TModel of Model
 *
 * @extends BulkCollectionAction<TModel, KeyInput>
 */
abstract class OpenDocuments extends BulkCollectionAction
{
    /** @use ActsOnDocument<TModel> */
    use ActsOnDocument;

    // What a request makes before a browser or a proxy gives up on it.
    private const int LARGEST = 50;

    public function ability(): string
    {
        return $this->document()->ability();
    }

    public function definition(Definition $action): Definition
    {
        $document = $this->document()->defined();
        $action->name("open-selected-{$this->document()->id()}")
            ->label($document->pluralLabel ?? $document->label)
            ->icon($document->icon)
            ->openable()
            ->deselectRecordsAfterCompletion();
        if ($document->isQueued) {
            $action->queued();
        }

        return self::askKey($action, $document);
    }

    /** @param Collection<int, TModel> $records */
    public function handle(Collection $records, KeyInput|NoInput $input): ActionResult
    {
        $document = $this->document()->defined();
        if (! $document->isQueued && $records->count() > self::LARGEST) {
            return ActionResult::danger(__('Select at most :count records at once.', ['count' => self::LARGEST]));
        }
        $key = $input instanceof KeyInput ? $input->key : '';
        try {
            // One after another, since a browser prints each with its own memory.
            $files = array_map(fn (Model $record): PrintedDocument => $this->file($record, $key), array_values($records->all()));
            $file = count($files) === 1 ? $files[0] : new PrintedDocument(
                PrintedDocument::fileName($document->pluralLabel ?? $document->label),
                Merger::merge(array_column($files, 'contents')),
            );
        } catch (Throwable $failure) {
            return self::notMade($failure);
        }

        return self::download($file);
    }
}
