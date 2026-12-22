<?php

declare(strict_types=1);

namespace Halogen\Tests\Contract;

/**
 * What the contract's definitions say of their PHP types. A definition with properties, a list of values or only such
 * definitions to choose from has a class, an enum or an interface of its name. Any other one is a type that PHP has.
 *
 * @phpstan-type Node array<string, mixed>
 * @phpstan-type Shape array{tags: array<string, mixed>, spreads: array<string, array{type: string, pattern: ?string, place: ?string}>, properties: array<string, array{type: string, optional: bool, place: string}>}
 */
final class Definitions
{
    /** The definitions whose type isn't the one that their schema gives. */
    public const array TYPES = [
        'Color' => 'Color|CustomColor',
        'Derive' => 'Derive|DeriveTemplate',
        'FilterValue' => 'FilterValue',
        'Icon' => 'CustomIcon|Icon',
        'IconElement' => 'IconElement',
        'LucideIcon' => 'Icon',
        'Records' => 'CursorPaginator<int, ResourceRecord>|Paginator<int, ResourceRecord>',
        // `2xl` can't name a property.
        'ResponsiveColumnSpan' => "Map<'full'|int>",
        'ResponsiveCount' => 'Map<int>',
        'ResponsiveOrder' => 'Map<int>',
    ];

    /** The classes that write themselves, since a property of theirs isn't one on the wire. */
    public const array CUSTOM = ['FilterValue', 'IconElement', 'ResourceRecord'];

    public const array UNTYPED = [
        'BulkSelection' => "BulkActionRun's own properties.",
        'CursorPaginator' => "Laravel's own paginator writes it.",
        'ErrorResponse' => "Laravel's exception handler writes it.",
        'FilterParam' => 'Read from the query string.',
        'GroupParam' => 'Read from the query string.',
        'InertiaPage' => 'Inertia writes it, around the props of each page.',
        'LucideVersion' => 'A constant of the contract, which no value carries.',
        'Paginator' => "Laravel's own paginator writes it.",
        'PaginatorLink' => "Laravel's own paginator writes it.",
        'PrecognitionHeaders' => 'Headers.',
        'QueryBuilderRule' => 'Read from the query string.',
        'SelectOptionPaginator' => "Laravel's own paginator writes it.",
        'SimplePaginator' => "Laravel's own paginator writes it.",
        'SortParam' => 'Read from the query string.',
        'TableQueryString' => 'Read from the query string.',
        'UndoHeaders' => 'Headers.',
        'UploadRequest' => 'Read from the query string.',
        'UploadTarget' => 'Read from the query string.',
        'ValidationErrorResponse' => "Laravel's exception handler writes it.",
    ];

    /** The objects that a definition describes in place, by where they are. */
    private const array NESTED = [
        'ColumnSummaries/additionalProperties' => 'ColumnSummary',
        'ColumnSummaries/additionalProperties/properties/icons/items' => 'SummaryIcon',
        'ColumnSummaries/additionalProperties/properties/range' => 'SummaryRange',
        'Mask/oneOf/1/properties/money' => 'MoneyMask',
        'WaitChunk/properties/data' => 'WaitChunkData',
    ];

    private const array OPEN_KEYS = [
        '^widget:.+$' => 'widgetData',
        '^relationManager:.+$' => 'relationManagerTables',
    ];

    /** @var array<string, array{file: string, schema: Node}>|null */
    private static ?array $all = null;

    /** @var array<string, string>|null */
    private static ?array $classes = null;

    /** @var array<string, Shape> */
    private static array $shapes = [];

    /** @return array<string, array{file: string, schema: Node}> */
    public static function all(): array
    {
        if (self::$all === null) {
            self::$all = [];
            foreach (glob(Contract::root().'/contract/v1/*.schema.json') ?: [] as $path) {
                /** @var array{'$defs': array<string, Node>} $file */
                $file = json_decode((string) file_get_contents($path), true, flags: JSON_THROW_ON_ERROR);
                foreach ($file['$defs'] as $name => $schema) {
                    self::$all[$name] = ['file' => basename($path), 'schema' => $schema];
                }
            }
        }

        return self::$all;
    }

    /** A schema's place for the validator, such as `contract/v1/query.schema.json#/$defs/SavedView`. */
    public static function ref(string $place): string
    {
        [$name] = explode('/', $place);

        return 'contract/v1/'.self::all()[$name]['file'].'#/$defs/'.$place;
    }

    /** @return Node */
    public static function at(string $place): array
    {
        $keys = explode('/', $place);
        $node = self::all()[array_shift($keys)]['schema'];
        foreach ($keys as $key) {
            $node = self::node($node[$key]);
        }

        return $node;
    }

    /** @return array<string, string> The place of each class's schema, by the class's name. */
    public static function classes(): array
    {
        if (self::$classes === null) {
            self::$classes = array_flip(self::NESTED);
            foreach (self::all() as $name => ['schema' => $schema]) {
                if (isset(self::UNTYPED[$name])) {
                    continue;
                }
                $hasClass = isset($schema['properties']) || isset($schema['allOf']) || self::isEmptyObject($schema);
                if ($hasClass && ! str_starts_with(self::TYPES[$name] ?? '', 'Map<')) {
                    self::$classes[$name] = $name;
                }
                foreach (self::branches($schema) as $key => $branch) {
                    if (isset($branch['properties'])) {
                        self::$classes[self::variant($name, $branch)] = "{$name}/{$key}";
                    }
                }
            }
        }

        return self::$classes;
    }

    /** @return array<string, list<string>> The names of an interface's classes and interfaces, by the interface's name. */
    public static function interfaces(): array
    {
        $interfaces = [];
        foreach (self::all() as $name => ['schema' => $schema]) {
            if (! isset(self::UNTYPED[$name]) && self::isInterface($name)) {
                foreach (array_keys(self::branches($schema)) as $key) {
                    $interfaces[$name][] = self::type("{$name}/{$key}");
                }
            }
        }

        return $interfaces;
    }

    /** @return array<string, list<string>> */
    public static function enums(): array
    {
        $enums = [];
        foreach (self::all() as $name => ['schema' => $schema]) {
            $values = self::values($schema);
            if ($values !== [] && ! isset(self::UNTYPED[$name])) {
                $enums[$name === 'LucideIcon' ? 'Icon' : $name] = $values;
            }
        }

        return $enums;
    }

    /** The type of the schema at a place, as a doc block writes it. */
    public static function type(string $place): string
    {
        $class = array_search($place, self::classes(), true);
        if ($class !== false) {
            return $class;
        }
        $node = self::at($place);
        if (is_string($node['$ref'] ?? null)) {
            return self::typeOf(self::target($node['$ref']));
        }
        $tagged = self::tagged($node);
        if ($tagged !== null) {
            return self::typeOf($tagged);
        }
        $branches = self::branches($node);
        if ($branches !== []) {
            return self::union(array_map(fn (string $key): string => self::type("{$place}/{$key}"), array_keys($branches)));
        }
        if (array_key_exists('const', $node)) {
            return self::literal($node['const']);
        }
        if (isset($node['enum'])) {
            return self::union(array_map(self::literal(...), (array) $node['enum']));
        }

        return self::union(array_map(fn (mixed $type): string => match ($type) {
            'string', 'null' => $type,
            'integer' => 'int',
            'boolean' => 'bool',
            'number' => 'float|int',
            'array' => self::listType($place, $node),
            'object' => self::mapType($place, $node),
            default => 'mixed',
        }, (array) ($node['type'] ?? 'unknown')));
    }

    /**
     * The definition that a union's schema tags with `allOf`: the tag, then the definition.
     *
     * @param  Node  $branch
     */
    public static function tagged(array $branch): ?string
    {
        [$tag, $target] = [...(array) ($branch['allOf'] ?? []), [], []];
        $ref = self::node($target)['$ref'] ?? null;

        return isset(self::node($tag)['properties']) && is_string($ref) ? self::target($ref) : null;
    }

    /** The type of a definition, as a doc block writes it. */
    public static function typeOf(string $definition): string
    {
        if (isset(self::TYPES[$definition])) {
            return self::TYPES[$definition];
        }

        return isset(self::enums()[$definition]) || self::isInterface($definition) ? $definition : self::type($definition);
    }

    /** @return Shape */
    public static function shape(string $class): array
    {
        if (! isset(self::$shapes[$class])) {
            $shape = self::shapeAt(self::classes()[$class], true);
            self::$shapes[$class] = ['tags' => self::unionTags($class) + $shape['tags']] + $shape;
        }

        return self::$shapes[$class];
    }

    /** @return Shape */
    private static function shapeAt(string $place, bool $isAlways): array
    {
        $node = self::at($place);
        /** @var array<string, mixed> $tags */
        $tags = [];
        /** @var array<string, array{type: string, pattern: ?string, place: ?string}> $spreads */
        $spreads = [];
        /** @var array<string, array{type: string, optional: bool, place: string}> $properties */
        $properties = [];
        $parts = [];
        foreach (array_keys((array) ($node['allOf'] ?? [])) as $index) {
            $part = self::at("{$place}/allOf/{$index}");
            $target = is_string($part['$ref'] ?? null) ? self::target($part['$ref']) : null;
            if ($target !== null && ! isset(self::UNTYPED[$target])) {
                $spreads[lcfirst($target)] = ['type' => $target, 'pattern' => null, 'place' => null];
            } else {
                $parts[] = self::shapeAt($target ?? "{$place}/allOf/{$index}", $isAlways);
            }
        }
        foreach (array_keys(self::branches($node)) as $key) {
            $parts[] = self::shapeAt("{$place}/{$key}", false);
        }
        foreach (self::nodes($node, 'properties') as $name => $property) {
            $isRequired = $isAlways && in_array($name, (array) ($node['required'] ?? []), true);
            $constant = is_string($property['$ref'] ?? null) ? self::at(self::target($property['$ref'])) : $property;
            if ($isRequired && array_key_exists('const', $constant)) {
                $tags[$name] = $constant['const'];
            } elseif ($property !== ['not' => true]) {
                $at = "{$place}/properties/{$name}";
                $properties[$name] = ['type' => self::type($at), 'optional' => ! $isRequired, 'place' => $at];
            }
        }
        foreach (array_keys(self::nodes($node, 'patternProperties')) as $pattern) {
            $at = "{$place}/patternProperties/{$pattern}";
            $spreads[self::OPEN_KEYS[$pattern]] = ['type' => 'Map<'.self::type($at).'>', 'pattern' => $pattern, 'place' => $at];
        }
        if (isset($node['properties']) && ($node['additionalProperties'] ?? null) === true) {
            $spreads['extra'] = ['type' => 'Map<mixed>', 'pattern' => '', 'place' => null];
        }
        foreach ($parts as $part) {
            $tags += $part['tags'];
            $spreads += $part['spreads'];
            $properties += $part['properties'];
        }

        return ['tags' => $tags, 'spreads' => $spreads, 'properties' => $properties];
    }

    /** @return array<string, mixed> The properties that a union adds to a class to tell it from the others. */
    public static function unionTags(string $class): array
    {
        $tags = [];
        foreach (self::all() as ['schema' => $schema]) {
            foreach (self::branches($schema) as $branch) {
                if (self::tagged($branch) === $class) {
                    foreach (self::nodes(self::node(((array) $branch['allOf'])[0]), 'properties') as $name => $property) {
                        $tags[$name] = $property['const'];
                    }
                }
            }
        }

        return $tags;
    }

    /**
     * @param  Node  $schema
     * @return array<string, Node> A union's schemas by their place in it.
     */
    public static function branches(array $schema): array
    {
        $branches = [];
        foreach (['anyOf', 'oneOf'] as $keyword) {
            foreach ((array) ($schema[$keyword] ?? []) as $index => $branch) {
                $branches["{$keyword}/{$index}"] = self::node($branch);
            }
        }

        return $branches;
    }

    public static function target(string $ref): string
    {
        return substr($ref, (int) strrpos($ref, '/') + 1);
    }

    /** Whether each of a union's schemas is a class or an interface. */
    private static function isInterface(string $definition): bool
    {
        if (isset(self::TYPES[$definition])) {
            return false;
        }
        $branches = self::branches(self::at($definition));

        return $branches !== [] && ! isset(self::classes()[$definition]) && array_all(
            array_keys($branches),
            function (string $key) use ($definition): bool {
                $type = self::type("{$definition}/{$key}");

                return isset(self::classes()[$type]) || (isset(self::all()[$type]) && $type !== $definition && self::isInterface($type));
            },
        );
    }

    /**
     * @param  Node  $schema
     * @return list<string>
     */
    private static function values(array $schema): array
    {
        $values = (array) ($schema['enum'] ?? []);
        foreach ((array) ($schema['oneOf'] ?? []) as $branch) {
            $value = self::node($branch)['const'] ?? null;
            if ($value !== null) {
                $values[] = $value;
            }
        }

        /** @var list<string> */
        return $values;
    }

    /** @param Node $schema */
    private static function isEmptyObject(array $schema): bool
    {
        return array_key_exists('additionalProperties', $schema) && self::node($schema['additionalProperties']) === ['not' => true] && ! isset($schema['patternProperties']);
    }

    /** @param Node $branch */
    private static function variant(string $union, array $branch): string
    {
        $tag = ((array) $branch['required'])[0];
        foreach ((array) $branch['properties'] as $property) {
            $tag = self::node($property)['const'] ?? $tag;
        }

        assert(is_string($tag));

        return $union.ucfirst($tag);
    }

    /** @param Node $node */
    private static function listType(string $place, array $node): string
    {
        if (isset($node['prefixItems'])) {
            $items = array_map(fn (int $index): string => self::type("{$place}/prefixItems/{$index}"), array_keys((array) $node['prefixItems']));

            return 'array{'.implode(', ', $items).'}';
        }

        return 'list<'.(isset($node['items']) ? self::type("{$place}/items") : 'mixed').'>';
    }

    /** @param Node $node */
    private static function mapType(string $place, array $node): string
    {
        $patterns = array_keys((array) ($node['patternProperties'] ?? []));
        $key = $patterns === [] ? 'additionalProperties' : "patternProperties/{$patterns[0]}";
        if ($patterns === [] && ! isset($node['additionalProperties'])) {
            return 'Map<mixed>';
        }

        return 'Map<'.self::type("{$place}/{$key}").'>';
    }

    private static function literal(mixed $value): string
    {
        return is_string($value) ? "'{$value}'" : (string) json_encode($value);
    }

    /** @param array<string> $types */
    public static function union(array $types): string
    {
        $types = array_unique(array_merge(...array_map(self::members(...), array_values($types))));
        sort($types);

        return in_array('mixed', $types, true) ? 'mixed' : implode('|', $types);
    }

    /** @return list<string> The types of a union, whatever theirs hold. */
    public static function members(string $type): array
    {
        preg_match_all('/(?:[^|<{]|(<(?:[^<>]|(?1))*>)|(\{(?:[^{}]|(?2))*\}))+/', $type, $matches);

        return $matches[0];
    }

    /**
     * @param  Node  $schema
     * @return array<string, Node>
     */
    private static function nodes(array $schema, string $keyword): array
    {
        /** @var array<string, mixed> $nodes */
        $nodes = $schema[$keyword] ?? [];

        return array_map(self::node(...), $nodes);
    }

    /**
     * A schema may also be `true` or `false`.
     *
     * @return Node
     */
    private static function node(mixed $schema): array
    {
        /** @var Node */
        return match ($schema) {
            true => [],
            false => ['not' => true],
            default => $schema,
        };
    }
}
