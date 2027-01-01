<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use LogicException;

/**
 * A document that a record prints as, such as an order's invoice: a view of the application's, its data and who may open it.
 *
 *     /** @extends Document<Order> *\/
 *     final class Invoice extends Document
 *     {
 *         public function definition(DocumentDefinition $document): DocumentDefinition
 *         {
 *             return $document->view('documents.invoice')->dataUsing(fn (Order $order): array => ['order' => $order])->kept();
 *         }
 *
 *         public function ability(): string { return 'view'; }
 *     }
 *
 * @template TModel of Model
 */
abstract class Document
{
    /**
     * @param  DocumentDefinition<TModel>  $document
     * @return DocumentDefinition<TModel>
     */
    abstract public function definition(DocumentDefinition $document): DocumentDefinition;

    /** The method of the model's policy that says who may open the document of a record. */
    abstract public function ability(): string;

    /** The one that says who may email it and make it again: whoever may open it, unless the document names another. */
    public function changesAbility(): string
    {
        return $this->ability();
    }

    /** What names the document in the table and in its actions, as in `open-invoice`. The kept files carry it, so it stays as it is. */
    public function id(): string
    {
        return Str::kebab(class_basename(static::class));
    }

    /**
     * @internal
     *
     * @return DocumentDefinition<TModel>
     */
    final public function defined(): DocumentDefinition
    {
        $id = $this->id();
        /** @var DocumentDefinition<TModel> $blank */
        $blank = new DocumentDefinition(__(ucfirst(str_replace('-', ' ', $id))));
        $defined = $this->definition($blank);
        $problems = [
            'needs an id() of 1 to 48 lowercase letters, digits and hyphens.' => strlen($id) > 48 || preg_match('/^[a-z0-9]+(?:-[a-z0-9]+)*$/D', $id) !== 1,
            'has no view().' => $defined->view === '',
            'is emailed, and an email carries the kept file: call kept().' => $defined->mail !== null && ! $defined->isKept,
            'has a retention() and keeps no file: call kept().' => $defined->retention !== null && ! $defined->isKept,
        ];
        $problem = array_find_key($problems, fn (bool $isBroken): bool => $isBroken);

        return $problem === null ? $defined : throw new LogicException(static::class." {$problem}");
    }
}
