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
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Operation;
use Halogen\Schema\OptionModals;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\Model;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;

/**
 * The fields of a form that choose, and what each opens for the user beside its options.
 *
 * @internal
 */
final readonly class FormChoices
{
    public function __construct(private PanelResources $resources, private ResourceAccess $access, private RelatedRecords $related, private RelatedItems $items) {}

    /**
     * A field that the user may choose in. One that shows its value alone offers nothing.
     *
     * @param  \Halogen\Resource<Model>  $resource
     *
     * @throws AuthorizationException
     */
    public function field(Resource $resource, string $name): Field
    {
        // A field of an item is at `sections.story.post_id`, whatever the item.
        $chain = FormTree::chain($resource->resolveForm()->fields, $name) ?: throw new NotFoundHttpException;
        foreach ($chain as $field) {
            // A field that the policy decides on each record is on some record's page.
            if (! self::isOpen($field) || ! $this->access->mayLetEdit($resource, $field)) {
                throw new AuthorizationException;
            }
            // The policy of the related records decides on their fields.
            if ($field instanceof RelatedRecord || $field instanceof Repeater && ! $field->isJson() && ! $field->isJoinTable) {
                $resource = $this->items->resourceOf($field);
            }
        }

        return $chain[count($chain) - 1];
    }

    /** @return Closure(Field, OfferedRecords): OptionModals */
    public function grant(): Closure
    {
        return function (Field $field, OfferedRecords $offered): OptionModals {
            $settings = $offered->settings;
            $related = self::isOpen($field) && ($settings->createsOption || $settings->editsOption || $settings->opensTable) ? $this->related->resourceOf($offered) : null;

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
     * @param  \Halogen\Resource<Model>  $resource
     * @param  'createOptionForm'|'editOptionForm'|'tableSelect'  $modal
     * @param  ?string  $type  The morph name of the records of a polymorphic relation's field.
     * @return array{OfferedRecords, \Halogen\Resource<Model>}
     *
     * @throws AuthorizationException
     */
    public function opened(Resource $resource, string $name, string $modal, ?string $type): array
    {
        $field = $this->field($resource, $name);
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

    private static function isOpen(Field $field): bool
    {
        return $field->writesOn(Operation::Create) || $field->writesOn(Operation::Edit);
    }
}
