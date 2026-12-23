<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Illuminate\Database\Eloquent\Model;

/**
 * @template TModel of Model
 * @template TInput of Input
 */
abstract class HasDefinition
{
    /** @var class-string<TModel> */
    protected string $model;

    /** The method of the model's policy that says who may run the action. */
    abstract public function ability(): string;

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
    final public static function using(Closure $configure): Item
    {
        return new Configured(static::class, $configure);
    }

    /** @return class-string<TModel> */
    final public function model(): string
    {
        return $this->model;
    }
}
