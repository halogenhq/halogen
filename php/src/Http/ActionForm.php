<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\Action\Input;
use Halogen\Eloquent\Conditions;
use Halogen\Files\FileSaves;
use Halogen\Form\Field;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;
use SensitiveParameter;

/**
 * What a browser sends of an action's modal.
 *
 * @internal
 */
final readonly class ActionForm
{
    public function __construct(private ActionSchema $schema, private RecordForm $form, private FileSaves $files) {}

    /**
     * Those that the user sees.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<Field>
     */
    public function fields(Resource $resource, BoundAction $action): array
    {
        return $this->schema->fields($resource, $action);
    }

    /**
     * Answers a live validation, which runs nothing.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<mixed>  $sent
     *
     * @throws ValidationException
     */
    public function check(Request $request, Resource $resource, BoundAction $action, #[SensitiveParameter] array $sent): void
    {
        $this->form->check($request, $resource, $this->fields($resource, $action), $sent, $action->form?->layouts() ?? [], action: $action);
    }

    /**
     * What a run takes. It tries the current password, so call it outside the run's transaction, which could take the
     * count of the tries back.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<mixed>  $sent
     *
     * @throws ValidationException
     */
    public function input(Resource $resource, BoundAction $action, #[SensitiveParameter] array $sent): Input
    {
        return $this->bind($resource, $action, $this->fields($resource, $action), $sent);
    }

    /**
     * What a run takes that stores the files that the user uploaded. It tries the current password, as `input()` does.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<mixed>  $sent
     *
     * @throws ValidationException
     */
    public function submitted(Resource $resource, BoundAction $action, #[SensitiveParameter] array $sent): ModalInput
    {
        $fields = $this->fields($resource, $action);

        return new ModalInput($this->files, $resource, $action, $fields, $this->taken($resource, $action, $fields, $sent));
    }

    /**
     * What a link takes, by field. No action of the host's gets it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<mixed>  $sent
     * @return array<string, mixed>
     *
     * @throws ValidationException
     */
    public function values(Resource $resource, BoundAction $action, array $sent): array
    {
        return $this->form->input($resource, $this->fields($resource, $action), $sent, action: $action);
    }

    /**
     * What a request takes that brings no password, because another one asked for it, or will.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<mixed>  $sent
     *
     * @throws ValidationException
     */
    public function withoutPassword(Resource $resource, BoundAction $action, #[SensitiveParameter] array $sent): Input
    {
        return $this->bind($resource, $action, $this->others($resource, $action), $sent, isConfirmed: true);
    }

    /**
     * What a run that waits keeps of what the browser sent: nothing of a field that the user doesn't see, and no
     * current password.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<mixed>  $sent
     * @return array<mixed>
     */
    public function kept(Resource $resource, BoundAction $action, #[SensitiveParameter] array $sent): array
    {
        $names = array_map(fn (Field $field): string => $field->name(), $this->others($resource, $action));

        return array_intersect_key($sent, array_flip([...$names, ...array_filter([$action->selectedField()])]));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<Field>
     */
    private function others(Resource $resource, BoundAction $action): array
    {
        return array_values(array_filter($this->fields($resource, $action), fn (Field $field): bool => ! RecordForm::isCurrentPassword($field)));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $fields
     * @param  array<mixed>  $sent
     */
    private function bind(Resource $resource, BoundAction $action, array $fields, #[SensitiveParameter] array $sent, bool $isConfirmed = false): Input
    {
        return $action->input($this->taken($resource, $action, $fields, $sent, $isConfirmed));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $fields
     * @param  array<mixed>  $sent
     * @return array<string, mixed>
     */
    private function taken(Resource $resource, BoundAction $action, array $fields, #[SensitiveParameter] array $sent, bool $isConfirmed = false): array
    {
        $values = $this->form->input($resource, $fields, $sent, action: $action, isConfirmed: $isConfirmed);
        $selected = $action->selectedField();

        return $selected === null ? $values : [...$values, $selected => $this->selected($resource, $sent[$selected] ?? [])];
    }

    /**
     * The route keys of the ticked rows that the user reaches.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<int|string>
     */
    private function selected(Resource $resource, mixed $sent): array
    {
        abort_if(! is_array($sent) || count($sent) > $resource->resolveTable()->maxSelectableRecords, 422);
        $query = $resource->scopedQuery();
        $model = $query->getModel();
        $name = $model->getRouteKeyName();
        $keys = array_filter($sent, fn (mixed $key): bool => (is_int($key) || is_string($key)) && Conditions::takesKey($model, $name, $key));

        /** @var list<int|string> */
        return $query->whereIn($query->qualifyColumn($name), $keys)->orderBy($model->getQualifiedKeyName())->pluck($query->qualifyColumn($name))->all();
    }
}
