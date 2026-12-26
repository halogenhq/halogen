<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Halogen\Resource;
use Illuminate\Support\Str;
use ReflectionMethod;
use ReflectionNamedType;
use Throwable;
use TypeError;

/**
 * What to write in place of a column that a builder's constructor doesn't take, where PHP's own error names only types.
 *
 * @internal
 */
final class MisplacedColumn
{
    /** @param Resource<*>|null $resource The one whose columns the declaration takes, or null for a page's data. */
    public static function reason(Throwable $error, ?Resource $resource = null): string
    {
        $call = $error instanceof TypeError ? $error->getTrace()[0] ?? [] : [];
        if (preg_match('/^[\w\\\\]+::(?:make|relationship)\(\): Argument #(\d+) \(\$\w+\) must be of type ([\w\\\\]+), ([\w\\\\]+) given/', $error->getMessage(), $found) !== 1 || ! isset($call['class'])) {
            return $error->getMessage();
        }
        [, $position, $expected, $given] = $found;
        $builder = $call['class'];
        // PHP leaves the arguments out where `zend.exception_ignore_args` is on, as in production.
        $value = $call['args'][(int) $position - 1] ?? null;
        $of = '$'.Str::camel(class_basename($value instanceof Column || $value instanceof Relation || $value instanceof RelatedColumn ? $value->model() : $resource?->model() ?? 'data'));
        $isPath = is_string($value) && preg_match('/^\w+(\.\w+)?$/D', $value) === 1;

        return match (true) {
            $expected === Column::class && $given === RelatedColumn::class => self::ofRelation($builder, $value instanceof RelatedColumn ? "{$value->relation()}.{$value->name()}" : null, $of),
            $expected === Column::class && $given === Relation::class => self::relation($builder, $value instanceof Relation ? $value->name() : null, $of),
            $expected === RelatedColumn::class && $given === Column::class && method_exists($builder, 'make') => self::subject($value instanceof Column ? $value->name() : null).' is a column of the model itself. Use '.self::call($builder, 'make', $value instanceof Column ? "{$of}->{$value->name()}" : '').'.',
            in_array($expected, [Column::class, RelatedColumn::class], true) && $given === 'string' => self::subject($isPath ? $value : null).' is a string. Take the column from the argument of the method'.($isPath ? ': '.self::path($builder, $value, $of) : '').'.',
            default => $error->getMessage(),
        };
    }

    private static function ofRelation(string $builder, ?string $path, string $of): string
    {
        return self::subject($path).' is a column of a relation. '.(self::takes($builder, 'relationship') === RelatedColumn::class
            ? 'Use '.self::path($builder, $path, $of).'.'
            : class_basename($builder).' takes a column of the model itself.');
    }

    private static function relation(string $builder, ?string $name, string $of): string
    {
        return self::subject($name).' is a relation. '.match (self::takes($builder, 'relationship')) {
            Relation::class => 'Use '.self::call($builder, 'relationship', $name === null ? '' : "{$of}->{$name}").'.',
            RelatedColumn::class => 'Name one of its columns in '.self::call($builder, 'relationship', $name === null ? '' : "{$of}->{$name}->...").'.',
            default => class_basename($builder).' takes a column of the model itself.',
        };
    }

    private static function path(string $builder, ?string $path, string $of): string
    {
        $isRelated = $path === null || str_contains($path, '.');

        return self::call($builder, $isRelated && self::takes($builder, 'relationship') === RelatedColumn::class ? 'relationship' : 'make', $path === null ? '' : "{$of}->".str_replace('.', '->', $path));
    }

    private static function call(string $builder, string $method, string $argument): string
    {
        return class_basename($builder)."::{$method}({$argument})";
    }

    private static function subject(?string $name): string
    {
        return $name === null ? 'The argument' : "[{$name}]";
    }

    /** The type of the constructor's first parameter. */
    private static function takes(string $builder, string $method): ?string
    {
        $type = method_exists($builder, $method) ? ((new ReflectionMethod($builder, $method))->getParameters()[0] ?? null)?->getType() : null;

        return $type instanceof ReflectionNamedType ? $type->getName() : null;
    }
}
