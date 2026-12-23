<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\Action\UrlAction;
use Halogen\Form\Field;
use Halogen\Resource;
use Halogen\Table\Column;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Database\Eloquent\Model;
use ReflectionMethod;

/**
 * What the model's policy lets the user do. A model without a policy, or a policy without the method, lets them do nothing.
 *
 * @internal
 */
final readonly class ResourceAccess
{
    public function __construct(private Gate $gate) {}

    /** @param Resource<*> $resource */
    public function inspect(Resource $resource, string $ability, ?Model $record = null): Response
    {
        if ($ability === 'view' && ! $this->hasMethod($resource->model(), 'view')) {
            $ability = 'update';
        }

        return $this->gate->inspect($ability, $record ?? $resource->model());
    }

    /** @param Resource<*> $resource */
    public function allows(Resource $resource, string $ability, ?Model $record = null): bool
    {
        return $this->inspect($resource, $ability, $record)->allowed();
    }

    /** @param Resource<*> $resource */
    public function authorize(Resource $resource, string $ability, ?Model $record = null): void
    {
        $this->inspect($resource, $ability, $record)->authorize();
    }

    /**
     * Whether the user sees a field or a column. Without a record, one that its policy decides for each record stays out.
     *
     * @param  Resource<*>  $resource
     */
    public function shows(Resource $resource, Field|Column $item, ?Model $record): bool
    {
        return $this->lets($resource, $item->ability, $record);
    }

    /**
     * Whether the user may change a field that they see.
     *
     * @param  Resource<*>  $resource
     */
    public function edits(Resource $resource, Field $field, ?Model $record): bool
    {
        return $this->lets($resource, $field->editableAbility, $record);
    }

    /** @param Resource<*> $resource */
    public function decidesByRecord(Resource $resource, Column $item): bool
    {
        return $item->ability !== null && $this->takesRecord($resource, $item->ability);
    }

    /**
     * Whether the user may change the field of a new record, or perhaps of one that the policy decides on.
     *
     * @param  Resource<*>  $resource
     */
    public function mayLetEdit(Resource $resource, Field $field): bool
    {
        return array_all(
            array_filter([$field->ability, $field->editableAbility]),
            fn (string $ability): bool => $this->takesRecord($resource, $ability) || $this->lets($resource, $ability, null),
        );
    }

    /** @param Resource<*> $resource */
    private function lets(Resource $resource, ?string $ability, ?Model $record): bool
    {
        return $ability === null || ($record !== null || ! $this->takesRecord($resource, $ability))
            && $this->gate->inspect($ability, $record ?? $resource->model())->allowed();
    }

    /** @param Resource<*> $resource */
    private function takesRecord(Resource $resource, string $ability): bool
    {
        $policy = $this->gate->getPolicyFor($resource->model());

        return is_object($policy) && method_exists($policy, $ability)
            && (new ReflectionMethod($policy, $ability))->getNumberOfRequiredParameters() > 1;
    }

    /**
     * Whether the action's policy lets the user run it, on the record where it runs on one.
     *
     * @param  Resource<*>  $resource
     */
    public function answers(Resource $resource, BoundAction $action, ?Model $record): Response
    {
        $shown = $action->definition;

        return match (true) {
            $action->handler !== null => $this->gate->inspect($action->handler->ability(), $record ?? $resource->model()),
            $shown instanceof UrlAction => $shown->ability === null ? Response::allow() : $this->gate->inspect($shown->ability, $shown->abilityModel ?? $record ?? $resource->model()),
            $action->isBuiltin('replicate') => $this->replicates($resource, $record),
            default => $this->inspect($resource, $action->isBuiltin('edit') ? 'update' : $action->name, $record),
        };
    }

    /**
     * Refuses an action that the user sees nowhere on the record, or sees disabled.
     *
     * @param  Resource<*>  $resource
     */
    public function authorizeAction(Resource $resource, BoundAction $action, ?Model $record): void
    {
        abort_if(! $action->isVisible($record) || $action->isDisabled($record), 403);
        $this->answers($resource, $action, $record)->authorize();
    }

    /**
     * A copy reads the record and creates another, and the policy's `replicate` may refuse it where it has one.
     *
     * @param  Resource<*>  $resource
     */
    private function replicates(Resource $resource, ?Model $record): Response
    {
        $answer = $this->inspect($resource, 'view', $record);
        if ($answer->allowed()) {
            $answer = $this->inspect($resource, 'create');
        }

        return $answer->allowed() && $this->hasMethod($resource->model(), 'replicate') ? $this->inspect($resource, 'replicate', $record) : $answer;
    }

    /** @param class-string<Model> $model */
    private function hasMethod(string $model, string $ability): bool
    {
        $policy = $this->gate->getPolicyFor($model);

        return is_object($policy) && is_callable([$policy, $ability]);
    }
}
