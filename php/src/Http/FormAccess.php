<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Form\ListField;
use Halogen\Form\Repeater;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;

/**
 * What the user sees of a form's fields, and which of them they may change.
 *
 * @internal
 */
final readonly class FormAccess
{
    public function __construct(private ResourceAccess $access, private RelatedItems $items) {}

    /**
     * Those that the user sees. One that they may not change is read-only.
     *
     * @param  Resource<*>  $resource
     * @param  array<Field>  $fields
     * @return list<Field>
     */
    public function seen(Resource $resource, array $fields, ?Model $record): array
    {
        $seen = [];
        foreach ($fields as $field) {
            if (! $this->access->shows($resource, $field, $record)) {
                continue;
            }
            $isWritable = ! $field instanceof ListField || $this->narrow($resource, $field, $record);
            $seen[] = $isWritable && $this->access->edits($resource, $field, $record) ? $field : $field->lock();
        }

        return $seen;
    }

    /**
     * Leaves the fields of the items that the user sees.
     *
     * @param  Resource<*>  $resource
     * @return bool Whether the user may write the list. A save writes a list in a column whole, so one with a field that they may not write stays as it is.
     */
    private function narrow(Resource $resource, ListField $list, ?Model $record): bool
    {
        // The related records have a policy of their own, which decides on each as it is written.
        [$holder, $record] = $list instanceof Repeater && ! $list->isJson() && ! $list->isJoinTable ? [$this->items->resourceOf($list), null] : [$resource, $record];
        $isWhole = true;
        foreach ($list->itemForms() as $form) {
            $seen = $this->seen($holder, $form->form->fields, $record);
            $isWhole = $isWhole && count($seen) === count($form->form->fields) && ! array_any($seen, fn (Field $field): bool => $field->isLocked);
            $form->narrow($seen);
        }

        return $isWhole || ! $list->isJson();
    }
}
