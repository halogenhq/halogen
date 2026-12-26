<?php

declare(strict_types=1);

namespace Halogen\Action;

use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Str;
use ReflectionIntersectionType;
use ReflectionMethod;
use ReflectionNamedType;
use ReflectionType;
use ReflectionUnionType;

/**
 * An action's `handle()`. It names the host's own types, so no parent can declare it for PHP to check.
 *
 * @internal
 */
final readonly class HandleMethod
{
    /**
     * What keeps a run from calling it, for the boot check.
     *
     * @param  Action<*, *>|BulkAction<*, *>|BulkCollectionAction<*, *>|ResourceAction<*, *>  $action
     * @param  class-string<Input>|null  $input
     */
    public static function problem(Action|BulkAction|BulkCollectionAction|ResourceAction $action, ?string $input): ?string
    {
        $input ??= NoInput::class;
        $given = match (true) {
            $action instanceof ResourceAction => ['input' => $input],
            $action instanceof BulkCollectionAction => ['records' => Collection::class, 'input' => $input],
            default => [Str::camel(class_basename($action->model())) => $action->model(), 'input' => $input],
        };
        $named = array_diff($given, [NoInput::class]);
        $write = 'Write `public function handle('.implode(', ', array_map(fn (string $type, string $name): string => class_basename($type)." \${$name}", $named, array_keys($named))).')`.';
        if (! method_exists($action, 'handle') || ! ($handle = new ReflectionMethod($action, 'handle'))->isPublic() || $handle->isStatic()) {
            return "has no public handle(), which a run calls. {$write}";
        }
        $types = array_values($given);
        foreach ($handle->getParameters() as $at => $parameter) {
            if (! isset($types[$at])) {
                if ($parameter->isOptional()) {
                    break;
                }

                return "has a handle() that requires \${$parameter->getName()}, which a run doesn't give. {$write}";
            }
            if (! self::takes($parameter->getType(), $types[$at])) {
                return "has a handle() whose \${$parameter->getName()} doesn't take the ".class_basename($types[$at])." that a run gives. {$write}";
            }
        }
        $answer = $handle->getReturnType();
        $isAnswer = $answer === null || $answer instanceof ReflectionNamedType && in_array($answer->getName(), [ActionResult::class, 'mixed', 'never', 'null', 'void'], true);

        return $isAnswer || $action instanceof BulkAction ? null : 'has a handle() that returns something else than an ActionResult or null.';
    }

    /** @param class-string $class */
    private static function takes(?ReflectionType $type, string $class): bool
    {
        return match (true) {
            $type instanceof ReflectionNamedType => in_array($type->getName(), ['mixed', 'object'], true) || is_a($class, $type->getName(), true),
            $type instanceof ReflectionUnionType => array_any($type->getTypes(), fn (ReflectionType $one): bool => self::takes($one, $class)),
            $type instanceof ReflectionIntersectionType => array_all($type->getTypes(), fn (ReflectionType $one): bool => self::takes($one, $class)),
            default => true,
        };
    }
}
