<?php

declare(strict_types=1);

namespace Halogen\Collaboration;

use Halogen\Form\Condition;
use Halogen\Form\Field;
use Halogen\Form\FieldStates;
use Halogen\Form\FormValues;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordValues;
use Halogen\Http\ResourceAccess;
use Halogen\Resource;
use Halogen\Schema\Expr;
use Halogen\Schema\FieldBase;
use Halogen\Schema\Operation;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\ModelNotFoundException;

/**
 * Who may write a document: whoever could save its field on the Edit page now.
 *
 * @internal
 */
final readonly class DocumentAccess
{
    public function __construct(private Documents $documents, private ResourceAccess $access, private RecordForm $form, private RecordValues $values) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Builder<Model>  $record  From the resource's scope.
     *
     * @throws AuthorizationException
     * @throws ModelNotFoundException<Model>
     */
    public function join(Resource $resource, Builder $record, string $name): Document
    {
        $field = array_find($resource->resolveForm()->fields, fn (Field $one): bool => $one->name() === $name);
        $found = $record->firstOrFail();
        $document = $field === null ? null : $this->documents->of($resource, $found, $field, $name);
        abort_if($document === null, 404);
        $this->access->authorize($resource, 'update', $found);

        return $this->isWritable($resource, $found, $name) ? $document : throw new AuthorizationException;
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function isWritable(Resource $resource, Model $record, string $name): bool
    {
        if ($resource->formLocked($record) !== null) {
            return false;
        }
        $fields = array_values(array_filter($this->form->fields($resource, $record), fn (Field $field): bool => $field->showsOn(Operation::Edit)));
        $field = array_find($fields, fn (Field $one): bool => $one->name() === $name);
        if ($field === null || ! $field->writesOn(Operation::Edit)) {
            return false;
        }
        $values = new FormValues($this->values->fields($record, $fields));
        $states = FieldStates::resolve(array_map(fn (Field $one): FieldBase => $one->base(), $fields), $values);
        [$visible, $hidden] = [$field->base()->visibleWhen, $field->base()->hiddenWhen];

        return $states->unsettled === [] && ! in_array($name, $states->excluded, true)
            && ! ($visible instanceof Expr && ! Condition::holds($visible, $values)) && ! ($hidden instanceof Expr && Condition::holds($hidden, $values));
    }
}
