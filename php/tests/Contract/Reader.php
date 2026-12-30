<?php

declare(strict_types=1);

namespace Halogen\Tests\Contract;

use BackedEnum;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\FilterValue;
use Halogen\Schema\IconElement;
use Halogen\Schema\Map;
use Halogen\Schema\ResourceRecord;
use Illuminate\Pagination\LengthAwarePaginator;
use RuntimeException;

/** Reads a decoded document into the PHP types, as its schema says. What a type can't hold is missing once it's written. */
final class Reader
{
    /** @var array<string, bool> */
    private static array $valid = [];

    /** @param string $place A definition's name, with the path to a schema inside it. */
    public static function read(string $place, mixed $value): mixed
    {
        return str_contains($place, '/') ? self::value($place, $value) : self::definition($place, $value);
    }

    private static function definition(string $name, mixed $value): mixed
    {
        $enum = 'Halogen\\Schema\\'.($name === 'LucideIcon' ? 'Icon' : $name);

        return match (true) {
            $name === 'Color' && is_string($value) && str_starts_with($value, 'custom:') => new CustomColor(substr($value, 7)),
            $name === 'Icon' && is_string($value) && str_starts_with($value, 'custom:') => new CustomIcon(substr($value, 7)),
            $name === 'FilterValue' => self::filterValue($value),
            $name === 'IconElement' => self::iconElement($value),
            $name === 'Records' => self::paginator($value),
            $name === 'ResourceRecord' => self::record($value),
            is_string($value) && is_subclass_of($enum, BackedEnum::class) => $enum::from($value),
            isset(Definitions::classes()[$name]) => self::instance($name, $value),
            default => self::value($name, $value),
        };
    }

    private static function value(string $place, mixed $value): mixed
    {
        if ($value === null) {
            return null;
        }
        $class = array_search($place, Definitions::classes(), true);
        if ($class !== false && str_contains($place, '/')) {
            return self::instance($class, $value);
        }
        $node = Definitions::at($place);
        if (is_string($node['$ref'] ?? null)) {
            return self::definition(Definitions::target($node['$ref']), $value);
        }
        $tagged = Definitions::tagged($node);
        if ($tagged !== null) {
            return self::definition($tagged, $value);
        }
        $branches = array_keys(Definitions::branches($node));
        if ($branches !== []) {
            return self::value("{$place}/".self::branch($place, $branches, $value), $value);
        }
        if (is_array($value)) {
            $isTuple = isset($node['prefixItems']);

            return isset($node['items']) || $isTuple
                ? array_map(fn (mixed $item, int $index): mixed => self::value($isTuple ? "{$place}/prefixItems/{$index}" : "{$place}/items", $item), $value, array_keys($value))
                : $value;
        }
        if (! is_object($value) || ($node['type'] ?? null) === null) {
            return $value;
        }

        $entries = [];
        foreach (get_object_vars($value) as $key => $entry) {
            $child = self::child($node, (string) $key);
            $entries[$key] = $child === null ? $entry : self::value("{$place}/{$child}", $entry);
        }

        return new Map($entries);
    }

    /** @param array<string, mixed> $node */
    private static function child(array $node, string $key): ?string
    {
        if (isset(((array) ($node['properties'] ?? []))[$key])) {
            return "properties/{$key}";
        }
        foreach (array_keys((array) ($node['patternProperties'] ?? [])) as $pattern) {
            if (preg_match("~{$pattern}~", $key) === 1) {
                return "patternProperties/{$pattern}";
            }
        }

        return is_array($node['additionalProperties'] ?? null) ? 'additionalProperties' : null;
    }

    private static function instance(string $class, mixed $value): object
    {
        $values = is_object($value) ? get_object_vars($value) : throw new RuntimeException("{$class} got ".json_encode($value));
        $shape = Definitions::shape($class);
        $arguments = [];
        foreach ($shape['properties'] as $name => ['place' => $place]) {
            if (array_key_exists($name, $values)) {
                $arguments[$name] = self::value($place, $values[$name]);
            }
        }
        if (! Definitions::has($class)) {
            return new Map([...$values, ...$arguments]);
        }
        foreach ($shape['spreads'] as $name => ['type' => $type, 'pattern' => $pattern, 'place' => $place]) {
            if ($pattern === null) {
                $arguments[$name] = self::instance($type, $value);

                continue;
            }
            $entries = [];
            foreach ($values as $key => $entry) {
                if (! isset($shape['properties'][$key]) && preg_match("~{$pattern}~", (string) $key) === 1) {
                    $entries[$key] = $place === null ? $entry : self::value($place, $entry);
                }
            }
            $arguments[$name] = new Map($entries);
        }
        $name = "Halogen\\Schema\\{$class}";
        assert(class_exists($name));

        return new $name(...$arguments);
    }

    /** @param non-empty-list<string> $branches */
    private static function branch(string $place, array $branches, mixed $value): string
    {
        foreach ($branches as $branch) {
            $ref = Definitions::ref("{$place}/{$branch}");
            if (self::$valid[$ref.json_encode($value)] ??= Contract::problems($ref, $value) === []) {
                return $branch;
            }
        }

        throw new RuntimeException("{$place} has nothing for ".json_encode($value));
    }

    private static function filterValue(mixed $value): FilterValue
    {
        if (is_object($value)) {
            return new FilterValue(new Map(array_map(self::filterValue(...), get_object_vars($value))));
        }

        /** @var string|list<string> $value */
        return new FilterValue($value);
    }

    private static function iconElement(mixed $value): IconElement
    {
        /** @var array{'path', object} $value */
        [$tag, $attributes] = $value;
        /** @var array<string> $attributes */
        $attributes = get_object_vars($attributes);

        return new IconElement($tag, new Map($attributes));
    }

    private static function record(mixed $value): ResourceRecord
    {
        assert(is_object($value));
        $known = (array) Definitions::at('ResourceRecord')['properties'];
        $attributes = [];
        $added = [];
        foreach (get_object_vars($value) as $name => $entry) {
            if (isset($known[$name])) {
                $added[substr($name, 1)] = self::value("ResourceRecord/properties/{$name}", $entry);
            } else {
                $attributes[$name] = $entry;
            }
        }

        /** @var array<string, mixed> $attributes */
        /** @var array{title?: string} $added */
        return new ResourceRecord($attributes, ...$added);
    }

    /**
     * A page as the document has it, since a presence case's isn't one that Laravel would count.
     *
     * @return LengthAwarePaginator<int, ResourceRecord>
     */
    private static function paginator(mixed $value): LengthAwarePaginator
    {
        assert(is_object($value) && isset($value->data) && is_array($value->data));
        $records = array_map(self::record(...), array_values($value->data));

        /** @var array<string, mixed> $page */
        $page = get_object_vars($value);

        return new class($records, $page) extends LengthAwarePaginator
        {
            /**
             * @param  list<ResourceRecord>  $records
             * @param  array<string, mixed>  $page
             */
            public function __construct(private readonly array $records, private readonly array $page)
            {
                parent::__construct($records, count($records), 1);
            }

            /** @return array<string, mixed> */
            public function toArray(): array
            {
                return ['data' => $this->records] + $this->page;
            }
        };
    }
}
