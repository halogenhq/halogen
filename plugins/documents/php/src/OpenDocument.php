<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Illuminate\Database\Eloquent\Model;
use Throwable;

/**
 * Opens a record's document over the page, `open-invoice`: the kept file, which the first opening makes, or else one made
 * from the record as it is.
 *
 * @template TModel of Model
 *
 * @extends Action<TModel, KeyInput>
 */
abstract class OpenDocument extends Action
{
    /** @use ActsOnDocument<TModel> */
    use ActsOnDocument;

    public function ability(): string
    {
        return $this->document()->ability();
    }

    public function definition(Definition $action): Definition
    {
        $document = $this->document()->defined();
        $action->name("open-{$this->document()->id()}")->label($document->label)->icon($document->icon)->openable();
        if ($document->keys !== null) {
            $action->fillUsing(fn (): KeyInput => new KeyInput($document->firstKey()));
        }

        return self::askKey($action, $document);
    }

    /** @param TModel $record */
    public function handle(Model $record, KeyInput|NoInput $input): ActionResult
    {
        try {
            $file = $this->file($record, $input instanceof KeyInput ? $input->key : '');
        } catch (Throwable $failure) {
            return self::notMade($failure);
        }

        return self::download($file);
    }
}
