<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Illuminate\Database\Eloquent\Model;

/**
 * @template TModel of Model|Input
 * @template TInput of Input
 */
abstract class HasDefinition
{
    /** @var class-string<TModel> Without one, the action runs on the model of whatever places it. */
    protected string $model;

    /**
     * @param  Definition<TModel, TInput>  $action
     * @return Definition<TModel, TInput>
     */
    public function definition(Definition $action): Definition
    {
        return $action;
    }

    /**
     * The action as one place shows it: `Publish::using(fn (Definition $action) => $action->iconButton())`.
     *
     * @param  Closure(Definition<TModel, TInput>): Definition<TModel, TInput>  $configure
     */
    final public static function using(Closure $configure): Configured
    {
        return new Configured(static::class, $configure);
    }

    /**
     * The action as a resource places it. One of a parent class, such as `Model`, runs on several resources.
     *
     * @internal
     *
     * @param  class-string<Model|Input>  $model
     */
    final public function on(string $model): static
    {
        if (isset($this->model) && ($this->model === $model || ! is_a($model, $this->model, true))) {
            return $this;
        }
        $placed = clone $this;
        /** @var class-string<TModel> $model */
        $placed->model = $model;

        return $placed;
    }

    /** @return class-string<TModel> The model of the resource whose list or page has the action, or the data of the page whose form does. */
    final public function model(): string
    {
        return $this->model;
    }
}
