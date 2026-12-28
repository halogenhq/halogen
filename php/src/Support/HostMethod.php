<?php

declare(strict_types=1);

namespace Halogen\Support;

use Halogen\Action\NoInput;
use ReflectionIntersectionType;
use ReflectionMethod;
use ReflectionNamedType;
use ReflectionType;
use ReflectionUnionType;

/**
 * A method that names the host's own types, such as an action's `handle()`, so no parent can declare it for PHP to check.
 *
 * @internal
 */
final readonly class HostMethod
{
    /**
     * @param  string  $caller  What calls it, such as `a run`.
     * @param  array<string, class-string>  $given  The arguments of a call, by the names that a message suggests.
     * @param  string|null  $answer  The class or type that a call reads, or null where it reads none.
     */
    public function __construct(
        private string $name,
        private string $caller,
        private array $given,
        private ?string $answer = null,
    ) {}

    /** What keeps the panel from calling it, for the boot check. */
    public function problem(object $host): ?string
    {
        if (! method_exists($host, $this->name) || ! ($method = new ReflectionMethod($host, $this->name))->isPublic() || $method->isStatic()) {
            return "has no public {$this->name}(), which {$this->caller} calls. {$this->suggestion()}";
        }
        $types = array_values($this->given);
        foreach ($method->getParameters() as $at => $parameter) {
            if (! isset($types[$at])) {
                if ($parameter->isOptional()) {
                    break;
                }

                return "has a {$this->name}() that requires \${$parameter->getName()}, which {$this->caller} doesn't give. {$this->suggestion()}";
            }
            if (! self::takes($parameter->getType(), $types[$at])) {
                return "has a {$this->name}() whose \${$parameter->getName()} doesn't take the ".class_basename($types[$at])." that {$this->caller} gives. {$this->suggestion()}";
            }
        }

        return $this->answer === null || self::answers($method->getReturnType(), $this->answer)
            ? null
            : "has a {$this->name}() that returns something else than ".class_basename($this->answer).' or null.';
    }

    private function suggestion(): string
    {
        $named = array_diff($this->given, [NoInput::class]);

        return "Write `public function {$this->name}(".implode(', ', array_map(fn (string $type, string $name): string => class_basename($type)." \${$name}", $named, array_keys($named))).')`.';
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

    // A wider type passes, since what it returns may still be the one.
    private static function answers(?ReflectionType $type, string $expected): bool
    {
        return $type === null || $type instanceof ReflectionNamedType && (in_array($type->getName(), [$expected, 'mixed', 'never', 'null', 'void'], true)
            || is_a($type->getName(), $expected, true) || is_a($expected, $type->getName(), true));
    }
}
