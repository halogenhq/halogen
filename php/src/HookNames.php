<?php

declare(strict_types=1);

namespace Halogen;

use Illuminate\Database\Eloquent\Model;
use ReflectionClass;
use ReflectionMethod;
use ReflectionNamedType;

/**
 * The methods of a resource or a relation manager that read like a hook and are none. PHP says nothing of one without
 * `#[\Override]`.
 *
 * @internal
 */
final class HookNames
{
    private const array OF_FILAMENT = [
        'mutateFormDataBeforeFill' => 'mutateBeforeFill',
        'mutateFormDataBeforeCreate' => 'mutateBeforeCreate',
        'mutateFormDataBeforeSave' => 'mutateBeforeSave',
    ];

    // Filament's hooks that Halogen has no hook for.
    private const array WITHOUT_A_HOOK = ['beforeFill', 'afterFill', 'beforeValidate', 'afterValidate'];

    /**
     * Those that Filament names so and whose own hook the class leaves out, so nothing else can be meant.
     *
     * @param  \Halogen\Resource<*>|RelationManager<*, *>  $declared
     * @return list<string>
     */
    public static function problems(Resource|RelationManager $declared): array
    {
        $problems = [];
        foreach (self::OF_FILAMENT as $name => $hook) {
            if (method_exists($declared, $name) && ! (new ReflectionMethod($declared, $name))->isPrivate() && (new ReflectionMethod($declared, $hook))->class === self::base($declared)) {
                $problems[] = $declared::class."::{$name}() is no hook, so the panel never runs it. Name it {$hook}(), or make a helper of yours private.";
            }
        }

        return $problems;
    }

    /**
     * Those that take what a hook takes, which may be helpers that the application calls itself.
     *
     * @param  \Halogen\Resource<*>|RelationManager<*, *>  $declared
     * @param  class-string<Model>  $model
     * @return list<string>
     */
    public static function advice(Resource|RelationManager $declared, string $model): array
    {
        $base = new ReflectionClass(self::base($declared));
        $advice = [];
        foreach ((new ReflectionClass($declared))->getMethods(ReflectionMethod::IS_PUBLIC | ReflectionMethod::IS_PROTECTED) as $method) {
            if ($method->isStatic() || $base->hasMethod($method->name) || isset(self::OF_FILAMENT[$method->name]) || preg_match('/^(before|after|mutate)[A-Z]/', $method->name, $prefix) !== 1) {
                continue;
            }
            if (in_array($method->name, self::WITHOUT_A_HOOK, true) || $method->isPublic() && self::takesRecord($method, $model)) {
                $hooks = array_filter(get_class_methods($base->name), fn (string $hook): bool => str_starts_with($hook, $prefix[1]));
                $advice[] = $declared::class."::{$method->name}() reads like a hook and is none, so the panel never runs it. The hooks are ".implode('(), ', $hooks).'(). One that your own code calls may stay.';
            }
        }

        return $advice;
    }

    /** @param class-string<Model> $model */
    private static function takesRecord(ReflectionMethod $method, string $model): bool
    {
        $type = ($method->getParameters()[0] ?? null)?->getType();

        return $type instanceof ReflectionNamedType && ($type->getName() === 'array' || is_a($model, $type->getName(), true));
    }

    /**
     * @param  \Halogen\Resource<*>|RelationManager<*, *>  $declared
     * @return class-string
     */
    private static function base(Resource|RelationManager $declared): string
    {
        return $declared instanceof Resource ? Resource::class : RelationManager::class;
    }
}
