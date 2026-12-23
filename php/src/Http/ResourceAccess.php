<?php

declare(strict_types=1);

namespace Halogen\Http;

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
        if ($item->ability === null) {
            return true;
        }
        if ($record === null && $this->decidesByRecord($resource, $item)) {
            return false;
        }

        return $this->gate->inspect($item->ability, $record ?? $resource->model())->allowed();
    }

    /** @param Resource<*> $resource */
    public function decidesByRecord(Resource $resource, Field|Column $item): bool
    {
        $policy = $this->gate->getPolicyFor($resource->model());

        return is_object($policy) && $item->ability !== null && method_exists($policy, $item->ability)
            && (new ReflectionMethod($policy, $item->ability))->getNumberOfRequiredParameters() > 1;
    }

    /** @param class-string<Model> $model */
    private function hasMethod(string $model, string $ability): bool
    {
        $policy = $this->gate->getPolicyFor($model);

        return is_object($policy) && is_callable([$policy, $ability]);
    }
}
