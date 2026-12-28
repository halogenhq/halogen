<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\FormTree;
use Halogen\Form\MorphKey;
use Halogen\Form\OfferedRecords;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Form\RichEditor;
use Halogen\RelatedValues\OffersOptions;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Operation;
use Halogen\Schema\OptionModals;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;

/**
 * The fields of a form that choose, and what each opens for the user beside its options.
 *
 * @internal
 */
final readonly class FormChoices
{
    public function __construct(private ResourceAccess $access, private RelatedRecords $related, private RelatedItems $items) {}

    /**
     * The page whose field the request asks about, which names the record that it edits. A page of its own form has one.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public static function operation(Resource $resource, Request $request): Operation
    {
        return match (true) {
            $resource instanceof PageResource => $resource->operation(),
            ListQuery::text($request->query('record')) === null => Operation::Create,
            default => Operation::Edit,
        };
    }

    /**
     * The field at a place after the lists that hold it: of two on one column that answer, the one that the operation's
     * page shows.
     *
     * @param  list<Field>  $fields
     * @return list<Field>
     */
    public static function chain(array $fields, string $name, Operation $operation): array
    {
        return FormTree::chain($fields, $name, shownOn: $operation, answers: self::answers(...))
            ?: FormTree::chain($fields, $name, answers: self::answers(...))
            ?: FormTree::chain($fields, $name);
    }

    /**
     * A field that the user may choose in. One that shows its value alone offers nothing.
     *
     * @param  \Halogen\Resource<Model>  $resource
     *
     * @throws AuthorizationException
     */
    public function field(Resource $resource, string $name, Operation $operation): Field
    {
        // A field of an item is at `sections.story.post_id`, whatever the item.
        $chain = self::chain($resource->resolveForm()->fields, $name, $operation) ?: throw new NotFoundHttpException;
        foreach ($chain as $field) {
            // A field that the policy decides on each record is on some record's page.
            if (! $field->isWritable() || ! $this->access->mayLetEdit($resource, $field)) {
                throw new AuthorizationException;
            }
            // The policy of the related records decides on their fields.
            if ($field instanceof RelatedRecord || $field instanceof Repeater && ! $field->isJson() && ! $field->isJoinTable) {
                $resource = $this->items->resourceOf($field);
            }
        }

        return $chain[count($chain) - 1];
    }

    /**
     * A field that the user may choose in, of the modal of an action that they may run.
     *
     * @param  list<Field>  $fields  Those that they see.
     *
     * @throws AuthorizationException
     */
    public static function inModal(array $fields, string $name): Field
    {
        $chain = self::chain($fields, $name, Operation::Create);
        if ($chain === [] || array_any($chain, fn (Field $field): bool => ! $field->writesOn(Operation::Create))) {
            throw new AuthorizationException;
        }

        return $chain[count($chain) - 1];
    }

    /** @return Closure(Field, OfferedRecords): OptionModals */
    public function grant(): Closure
    {
        return function (Field $field, OfferedRecords $offered): OptionModals {
            $settings = $offered->settings;
            $related = $field->isWritable() && ($settings->createsOption || $settings->editsOption || $settings->opensTable) ? $this->related->resourceOf($offered) : null;

            return $related === null ? new OptionModals : new OptionModals(
                createOptionForm: $settings->createsOption && $related->isPlaced() && $this->access->allows($related, 'create') ?: Absent::Property,
                editOptionForm: $settings->editsOption && $related->isPlaced() ?: Absent::Property,
                tableSelect: $settings->opensTable ?: Absent::Property,
            );
        };
    }

    /**
     * The related records of the field and their resource, where the user may open the modal.
     *
     * @param  'createOptionForm'|'editOptionForm'|'tableSelect'  $modal
     * @param  ?string  $type  The morph name of the records of a polymorphic relation's field.
     * @return array{OfferedRecords, \Halogen\Resource<Model>}
     *
     * @throws AuthorizationException
     */
    public function opened(Field $field, string $modal, ?string $type): array
    {
        $offered = $field instanceof ChoosesRecords ? $field->relatedRecords($type) : null;
        // A field of one model has no type, and a URL that names one asks for another field's records.
        if ($offered === null || $type !== null && ! $field instanceof MorphKey) {
            throw new AuthorizationException;
        }
        $related = $this->related->authorized($offered);
        if ($this->grant()($field, $offered)->{$modal} !== true) {
            throw new AuthorizationException;
        }

        return [$offered, $related];
    }

    /**
     * The chosen record that the user may edit.
     *
     * @param  \Halogen\Resource<Model>  $related
     *
     * @throws AuthorizationException
     */
    public function editable(OfferedRecords $offered, Resource $related, string $key): Model
    {
        $record = RecordQuery::whereKeyIs($related->scopedQuery(), $offered->key, $key)->firstOrFail();
        $this->access->authorize($related, 'update', $record);

        return $record;
    }

    private static function answers(Field $field): bool
    {
        return $field instanceof ChoosesRecords && $field->relatedRecords() !== null || $field instanceof RichEditor
            || $field->related instanceof OffersOptions || FieldOptions::offers($field);
    }
}
