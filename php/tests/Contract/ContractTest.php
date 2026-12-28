<?php

declare(strict_types=1);

use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Contract\Definitions;
use Halogen\Tests\Contract\Reader;
use Halogen\Tests\Contract\Samples;
use Halogen\Tests\TestCase;
use Illuminate\Pagination\CursorPaginator;
use Illuminate\Pagination\LengthAwarePaginator;
use Illuminate\Pagination\Paginator;

uses(TestCase::class);

/** @return iterable<string, array{string, object}> Every case of the corpus and every presence case, with its schema. */
function documents(): iterable
{
    /** @var object{cases: list<object{name: string}>} $file */
    foreach (Contract::files('conformance/corpus/v1') as $name => $file) {
        foreach ($file->cases as $case) {
            yield "{$name}: {$case->name}" => ['conformance/corpus/case.schema.json#/$defs/CorpusCase', $case];
        }
    }
    /** @var object{ref: string, document: object, cases: list<object{field: string, state: string, value?: mixed}>} $file */
    foreach (Contract::files('conformance/contract/v1') as $name => $file) {
        foreach ($file->cases as $case) {
            $document = get_object_vars($file->document);
            unset($document[$case->field]);
            if ($case->state !== 'absent') {
                $document[$case->field] = $case->state === 'null' ? null : $case->value ?? null;
            }
            yield "{$name}: {$case->field} {$case->state}" => ["contract/v1/{$file->ref}", (object) $document];
        }
    }
}

it('describes every case of the corpus and every presence case', function () {
    $problems = [];
    foreach (documents() as $name => [$schema, $document]) {
        $found = Contract::problems($schema, $document);
        if ($found !== []) {
            $problems[$name] = $found;
        }
    }

    expect($problems)->toBe([]);
});

it('refuses what it does not describe', function (string $component, bool $isRefused) {
    $form = json_decode('{"columns": {"default": 1}, "components": ['.$component.']}');

    expect(Contract::problems('contract/v1/schema.schema.json#/$defs/Form', $form) !== [])->toBe($isRefused);
})->with([
    'a text input' => ['{"component": "TextInput", "name": "title", "label": "Title", "required": false}', false],
    'a prop that a text input lacks' => ['{"component": "TextInput", "name": "title", "label": "Title", "required": false, "placeholderText": "A headline"}', true],
    'null for a prop that may only be absent' => ['{"component": "TextInput", "name": "title", "label": "Title", "required": false, "helperText": null}', true],
    "a plugin's component" => ['{"component": "MapPicker", "zoom": 13}', false],
]);

it('reads a value of each type and writes it back', function (string $definition) {
    foreach (Samples::of($definition) as $sample) {
        expect(Contract::problems(Definitions::ref($definition), $sample))->toBe([], (string) json_encode($sample));
        expectSame($definition, $sample);
    }
})->with(fn () => array_filter(array_keys(Definitions::all()), fn (string $name) => Definitions::has($name) || isset(Definitions::TYPES[$name])));

it('reads every case into its types and writes it back', function () {
    foreach (documents() as $name => [$schema, $document]) {
        foreach (definitionsIn($schema, $document) as [$definition, $value]) {
            expectSame($definition, $value, "{$name}: ");
        }
    }
});

it('gives each class the properties of its definition', function (string $class) {
    $shape = Definitions::shape($class);
    $expected = array_map(fn (array $spread) => $spread['type'], $shape['spreads']);
    foreach ($shape['properties'] as $name => ['type' => $type, 'optional' => $isOptional]) {
        $expected[$name] = Definitions::union($isOptional ? [$type, 'Absent'] : [$type]);
    }

    /** @var class-string $name */
    $name = "Halogen\\Schema\\{$class}";
    $reflection = new ReflectionClass($name);

    expect(declared($reflection))->toEqual($expected)
        ->and($reflection->getConstant('TAGS'))->toBe($shape['tags'])
        ->and($reflection->getConstant('SPREADS'))->toBe(array_keys($shape['spreads']));
})->with(fn () => array_diff(array_filter(array_keys(Definitions::classes()), Definitions::has(...)), Definitions::CUSTOM));

it('gives each union an interface that its members have', function (string $union, array $members) {
    /** @var list<string> $members */
    $typed = array_filter($members, Definitions::has(...));
    foreach ($typed as $member) {
        expect(is_subclass_of("Halogen\\Schema\\{$member}", "Halogen\\Schema\\{$union}"))->toBeTrue($member);
    }
})->with(function () {
    $interfaces = array_filter(Definitions::interfaces(), Definitions::has(...), ARRAY_FILTER_USE_KEY);

    return array_map(null, array_keys($interfaces), $interfaces);
});

it('gives each enum the values of its definition', function (string $name, array $values) {
    /** @var class-string<BackedEnum> $enum */
    $enum = "Halogen\\Schema\\{$name}";

    expect(array_column($enum::cases(), 'value'))->toBe($values);
})->with(function () {
    $enums = array_filter(Definitions::enums(), Definitions::has(...), ARRAY_FILTER_USE_KEY);

    return array_map(null, array_keys($enums), $enums);
});

it('has nothing in its namespace that the contract lacks', function () {
    $files = array_map(fn (string $path): string => basename($path, '.php'), glob(__DIR__.'/../../src/Schema/*.php') ?: []);
    $known = [...array_keys(Definitions::classes()), ...array_keys(Definitions::enums()), ...array_keys(Definitions::interfaces())];

    expect(array_values(array_diff($files, $known)))->toBe(['Absent', 'CustomColor', 'CustomIcon', 'Expression', 'FilterValue', 'IconElement', 'Map', 'SearchMode', 'ThemeMode', 'WireObject']);
});

it("describes the pages of Laravel's own paginators", function (string $definition, Closure $page) {
    $json = json_decode((string) json_encode($page()), flags: JSON_THROW_ON_ERROR);

    expect(Contract::problems("contract/v1/paginator.schema.json#/\$defs/{$definition}", $json))->toBe([]);
})->with([
    'a page' => ['Paginator', fn () => new LengthAwarePaginator([['id' => 1]], 30, 10, 2)],
    'an empty page' => ['Paginator', fn () => new LengthAwarePaginator([], 0, 10, 1)],
    'a page of options' => ['SelectOptionPaginator', fn () => new LengthAwarePaginator([['value' => '1', 'label' => 'Ada']], 30, 10, 2)],
    'a simple page' => ['SimplePaginator', fn () => new Paginator([['id' => 1], ['id' => 2]], 1, 1)],
    'a cursor page' => ['CursorPaginator', fn () => new CursorPaginator([['id' => 1], ['id' => 2]], 1, null, ['parameters' => ['id']])],
]);

/** Expects the type of a definition to write the value that it reads. */
function expectSame(string $definition, mixed $value, string $name = ''): void
{
    $written = json_decode(json_encode(Reader::read($definition, $value), JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION));

    expect(isSame($value, $written))->toBeTrue("{$name}{$definition} wrote ".json_encode($written).' for '.json_encode($value));
}

function isSame(mixed $a, mixed $b): bool
{
    if (is_object($a) && is_object($b) || is_array($a) && is_array($b)) {
        [$a, $b] = [(array) $a, (array) $b];

        return count($a) === count($b)
            && array_all($a, fn (mixed $value, int|string $key): bool => array_key_exists($key, $b) && isSame($value, $b[$key]));
    }

    // PHP decodes 1 and 1.0 as two types, and JSON has one number.
    return $a === $b || (is_int($a) || is_float($a)) && (is_int($b) || is_float($b)) && $a == $b;
}

/**
 * The values of the contract's definitions that a document holds, found through its schema.
 *
 * @return Generator<int, array{string, mixed}>
 */
function definitionsIn(string $schema, mixed $value): Generator
{
    [$file, $pointer] = explode('#/$defs/', $schema);
    if (str_starts_with($file, 'contract/')) {
        yield [$pointer, $value];

        return;
    }
    /** @var array{'$defs': array<string, array<string, mixed>>} $cases */
    $cases = json_decode((string) file_get_contents(Contract::root().'/'.$file), true, flags: JSON_THROW_ON_ERROR);
    yield from within($cases['$defs'], $cases['$defs'][$pointer], $value);
}

/**
 * @param  array<string, array<string, mixed>>  $definitions
 * @param  array<string, mixed>  $schema
 * @return Generator<int, array{string, mixed}>
 */
function within(array $definitions, array $schema, mixed $value): Generator
{
    $ref = $schema['$ref'] ?? null;
    if (is_string($ref)) {
        [$file, $target] = explode('#/$defs/', $ref);
        if ($file !== '') {
            if (Contract::problems(Definitions::ref($target), $value) === []) {
                yield [$target, $value];
            }

            return;
        }
        yield from within($definitions, $definitions[$target], $value);
    }
    /** @var list<array<string, mixed>> $branches */
    $branches = [...(array) ($schema['allOf'] ?? []), ...(array) ($schema['anyOf'] ?? []), ...(array) ($schema['oneOf'] ?? [])];
    foreach ($branches as $branch) {
        yield from within($definitions, $branch, $value);
    }
    if (is_array($value) && is_array($schema['items'] ?? null)) {
        foreach ($value as $item) {
            /** @var array<string, mixed> $items */
            $items = $schema['items'];
            yield from within($definitions, $items, $item);
        }
    }
    foreach (is_object($value) ? get_object_vars($value) : [] as $name => $property) {
        $child = ((array) ($schema['properties'] ?? []))[$name] ?? $schema['additionalProperties'] ?? null;
        if (is_array($child)) {
            /** @var array<string, mixed> $child */
            yield from within($definitions, $child, $property);
        }
    }
}

/**
 * The type of each of a constructor's parameters, from its doc block where that says more than PHP can.
 *
 * @param  ReflectionClass<object>  $class
 * @return array<string, string>
 */
function declared(ReflectionClass $class): array
{
    $constructor = $class->getConstructor();
    preg_match_all('/@param +(.+?) +\$(\w+)/', (string) $constructor?->getDocComment(), $matches);
    $documented = array_combine($matches[2], $matches[1]);

    $types = [];
    foreach ($constructor?->getParameters() ?? [] as $parameter) {
        $native = preg_replace(['/^\?(.+)$/', '/[\w\\\\]+\\\\/'], ['$1|null', ''], (string) $parameter->getType());
        $types[$parameter->getName()] = Definitions::union([$documented[$parameter->getName()] ?? (string) $native]);
    }

    return $types;
}
