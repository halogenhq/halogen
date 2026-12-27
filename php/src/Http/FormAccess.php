<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Accounts\PasswordConfirmation;
use Halogen\Form\Field;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Form\SaveButton;
use Halogen\Resource;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/**
 * What the user sees of a form's fields, and which of them they may change.
 *
 * @internal
 */
#[Scoped]
final readonly class FormAccess
{
    public function __construct(private ResourceAccess $access, private RelatedItems $items, private PasswordConfirmation $confirmation) {}

    /**
     * Those that the user sees. One that they may not change is read-only, and one that asks for a password that the panel
     * doesn't take is left out.
     *
     * @param  Resource<*>  $resource
     * @param  array<Field>  $fields
     * @return list<Field>
     */
    public function seen(Resource $resource, array $fields, ?Model $record): array
    {
        $seen = [];
        foreach ($fields as $field) {
            if (! $this->access->shows($resource, $field, $record) || $this->isConfirmedInstead($field)) {
                continue;
            }
            if ($field instanceof RelatedRecord) {
                $field = $this->related($resource, $field, $record);
                if ($field !== null) {
                    $seen[] = $field;
                }

                continue;
            }
            $isWritable = ! $field instanceof ListField || $this->narrow($resource, $field, $record);
            $seen[] = $isWritable && $this->access->edits($resource, $field, $record) ? $field : $field->lock();
        }

        return $seen;
    }

    /** @param Resource<*> $resource */
    public function offers(Resource $resource, SaveButton $button, ?Model $record): bool
    {
        return $this->access->form($resource, [], $record)->shows($button->shown);
    }

    /**
     * The fields that ask the user for a password that the panel doesn't take, which a confirmation stands for.
     *
     * @param  Resource<*>  $resource
     * @param  array<Field>  $fields
     * @return list<Field>
     */
    public function confirmed(Resource $resource, array $fields, ?Model $record): array
    {
        return array_values(array_filter($fields, fn (Field $field): bool => $this->isConfirmedInstead($field) && $this->access->shows($resource, $field, $record)));
    }

    private function isConfirmedInstead(Field $field): bool
    {
        if (! RecordForm::isCurrentPassword($field)) {
            return false;
        }
        $user = Auth::user();

        return $user !== null && ! $this->confirmation->hasPassword($user);
    }

    /**
     * The one related record as its own policy leaves it to the user, or null where they don't see it. The save asks again.
     *
     * @param  Resource<*>  $resource
     */
    private function related(Resource $resource, RelatedRecord $field, ?Model $record): ?RelatedRecord
    {
        $form = $field->itemForms()[0];
        if ($field->manager !== null) {
            // The row of a join table has no policy.
            $form->narrow($this->seen($resource, $form->form->fields, null));

            return $form->fields === [] ? null : $field;
        }
        $holder = $this->items->resourceOf($field);
        $held = $record === null ? null : $this->items->one($record, $field);
        $isLocked = false;
        if ($held !== null) {
            $isLocked = ! $this->access->allows($holder, 'update', $held) || $holder->formLocked($held) !== null;
            if ($isLocked && ! $this->access->allows($holder, 'view', $held)) {
                return null;
            }
        } elseif ($record !== null && RelatedItems::hasOne($record, $field) || ! $this->access->allows($holder, 'create')) {
            // A save would put another in the place of one that the user can't reach.
            return null;
        }
        $form->narrow($this->seen($holder, $form->form->fields, $held));

        return $form->fields === [] ? null : ($isLocked ? $field->lock() : $field);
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
