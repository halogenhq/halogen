<?php

declare(strict_types=1);

use CuyZ\Valinor\Mapper\MappingError;
use Halogen\Schema\Absent;
use Halogen\Schema\CellState;
use Halogen\Schema\ColumnSummary;
use Halogen\Schema\SummaryIcon;
use Halogen\Schema\SummaryRange;
use Halogen\Schema\WireObject;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Contract\Occurrences;
use Halogen\Tests\Contract\Wire;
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

// Values of the definitions that no case holds, each as JSON.
const EXAMPLES = [
    'catalog.schema.json#/$defs/Catalog' => ['{}', '{"layout.back": "Back", "records.one": ":count record"}'],
    'errors.schema.json#/$defs/Problem' => [
        '{"title": "Not Found", "status": 404}',
        '{"title": "Unprocessable Content", "status": 422, "errors": [{"detail": "The title field is required.", "pointer": "/title"}, {"detail": "The record changed."}]}',
        '{"title": "Precondition Failed", "status": 412, "detail": "The record changed.", "record": {"id": 1, "title": "Rust", "$title": "Rust"}}',
    ],
    'errors.schema.json#/$defs/ProblemError' => ['{"detail": "The title field is required.", "pointer": "/title"}'],
    'icons.schema.json#/$defs/Icon' => ['"eye"', '"custom:forge-anvil"'],
    'icons.schema.json#/$defs/IconAlias' => ['"dashboardNavigationItem"'],
    'icons.schema.json#/$defs/IconElement' => ['["path", {"d": "M5 12h14", "stroke-width": "2"}]', '["path", {}]'],
    'icons.schema.json#/$defs/IconNode' => ['[["path", {"d": "M5 12h14"}]]'],
    'icons.schema.json#/$defs/IconNodes' => ['{}', '{"minus": [["path", {"d": "M5 12h14"}]], "custom:forge-anvil": [["rect", {"x": "1"}]]}'],
    'query.schema.json#/$defs/FilterValue' => ['"draft"', '["draft", "ready"]', '{"from": "2026-12-01", "tags": ["rust"], "range": {"min": "1"}}'],
    'query.schema.json#/$defs/SavedView' => [
        '{"id": "1", "name": "Mine", "state": {"query": "tab=draft", "layout": null}, "shared": false, "isDefault": true, "isOwn": true}',
    ],
    'query.schema.json#/$defs/TableState' => [
        '{"query": "", "layout": null}',
        '{"query": "sort=-title", "layout": {"columnVisibility": {}, "columnOrder": [], "pinned": ["title"], "columnSizing": {"title": 240}, "density": "compact"}}',
    ],
    'records.schema.json#/$defs/BulkActionRun' => [
        '{"keys": ["1", "2"], "versions": {"1": 3, "2": "2026-12-01"}, "input": {}}',
        '{"all": true, "except": ["3"], "input": {"note": "Seen", "count": 2}}',
    ],
    'records.schema.json#/$defs/ColumnSummaries' => [
        '{"fee": {"sum": "120.50", "average": null, "count": 2, "range": {"min": 1, "max": 2.5}, "custom": {"late": null, "median": 1.5}}, "stage": {"icons": [{"value": true, "count": 2}, {"value": null, "count": 0}]}}',
    ],
    'records.schema.json#/$defs/Outcome' => ['"notAttempted"'],
    'records.schema.json#/$defs/RecordAbility' => ['"update"'],
    'records.schema.json#/$defs/RecordGroup' => [
        '{"key": null, "title": null, "start": 0, "count": 2}',
        '{"key": "draft", "title": "Draft", "start": 0, "count": 2, "summaries": {"fee": "2.50"}}',
    ],
    'records.schema.json#/$defs/RecordOutcome' => [
        '{"key": "1", "outcome": "succeeded"}',
        '{"key": "2", "outcome": "rejected", "title": "Rust", "reason": "It is published."}',
    ],
    'records.schema.json#/$defs/RecordVersion' => ['3', '"2026-12-01T00:00:00Z"'],
    'records.schema.json#/$defs/ResourceRecord' => [
        '{}',
        '{"id": 1, "settings": {}, "$cells": {"title": {"color": "custom:brand", "icon": "eye", "disabled": true}}, "$locales": {"title": "en"}, "$maxValues": {"progress": 10}, "$peeks": {"author": "/admin/users/1/peek"}}',
    ],
    'records.schema.json#/$defs/TableSummaries' => ['{"all": null}', '{"all": {}, "page": {"fee": {"sum": 3}}}'],
    'uploads.schema.json#/$defs/FileFieldValue' => ['null', '"covers/1.png"', '["a.png", "b.png"]'],
    'uploads.schema.json#/$defs/UploadToken' => ['{"token": "abc"}'],
];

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

it('reads each value into its type and writes it back', function () {
    $values = [];
    foreach (documents() as $name => [$schema, $document]) {
        foreach (Occurrences::in($schema, $document) as [$ref, $value]) {
            $values[$ref.' '.json_encode($value)] ??= [$name, $ref, $value];
        }
    }
    foreach (EXAMPLES as $ref => $examples) {
        foreach ($examples as $example) {
            $value = json_decode($example, flags: JSON_THROW_ON_ERROR);
            expect(Contract::problems("contract/v1/{$ref}", $value))->toBe([], "{$ref} {$example}");
            $values[$ref.' '.$example] = [$example, $ref, $value];
        }
    }

    $problems = [];
    foreach ($values as [$name, $ref, $value]) {
        try {
            $written = Wire::roundTrip($ref, $value);
            if (! Wire::same($value, $written)) {
                $problems[] = "{$name}: {$ref} wrote ".json_encode($written).' for '.json_encode($value);
            }
        } catch (MappingError $error) {
            $problems[] = "{$name}: {$ref} {$error->getMessage()}";
        }
    }

    $typed = [];
    foreach (Wire::TYPES as $file => $types) {
        foreach (array_keys($types) as $definition) {
            $typed[] = "{$file}.schema.json#/\$defs/{$definition}";
        }
    }

    expect($problems)->toBe([])
        ->and(array_values(array_diff($typed, array_column($values, 1))))->toBe([]);
});

it('has a type, or a reason for none, for every definition of the areas that it covers', function () {
    foreach (Wire::TYPES as $file => $types) {
        $definitions = array_keys(definitions($file));
        $known = [...array_keys($types), ...array_keys(Wire::UNTYPED[$file] ?? [])];
        sort($definitions);
        sort($known);

        expect($known)->toBe($definitions, $file);
    }
});

it('gives each type the properties of its definition, absent or null where it allows', function (string $class, array $schema) {
    /** @var class-string $class */
    /** @var array{properties: array<string, array<string, mixed>>, required?: list<string>} $schema */
    $properties = [];
    foreach ((new ReflectionClass($class))->getConstructor()?->getParameters() ?? [] as $parameter) {
        $types = $parameter->getType() instanceof ReflectionUnionType ? $parameter->getType()->getTypes() : [$parameter->getType()];
        $isOptional = array_any($types, fn (?ReflectionType $type) => $type instanceof ReflectionNamedType && $type->getName() === Absent::class);
        $properties[$parameter->getName()] = [$isOptional, $parameter->allowsNull()];
    }

    $expected = [];
    foreach ($schema['properties'] as $name => $property) {
        $expected[$name] = [! in_array($name, $schema['required'] ?? [], true), allowsNull($property)];
    }

    expect($properties)->toEqual($expected);
})->with(function () {
    foreach (Wire::TYPES as $file => $types) {
        foreach ($types as $name => $type) {
            $definition = definitions($file)[$name];
            if (is_subclass_of($type, WireObject::class) && isset($definition['properties'])) {
                yield $type => [$type, $definition];
            }
        }
    }
    /** @var array{properties: array{icons: array{items: mixed}, range: mixed}} $summary */
    $summary = definitions('records')['ColumnSummaries']['additionalProperties'];
    yield ColumnSummary::class => [ColumnSummary::class, $summary];
    yield SummaryIcon::class => [SummaryIcon::class, $summary['properties']['icons']['items']];
    yield SummaryRange::class => [SummaryRange::class, $summary['properties']['range']];
    yield CellState::class => [CellState::class, definitions('schema')['CellState']];
});

it('gives each enum the values of its definition', function (string $enum, array $values) {
    /** @var class-string<BackedEnum> $enum */
    expect(array_column($enum::cases(), 'value'))->toBe($values);
})->with(function () {
    foreach (Wire::TYPES as $file => $types) {
        foreach ($types as $name => $type) {
            if (enum_exists($type)) {
                /** @var array{enum?: list<string>, oneOf: list<array{const: string}>} $definition */
                $definition = definitions($file)[$name];
                yield $type => [$type, $definition['enum'] ?? array_column($definition['oneOf'], 'const')];
            }
        }
    }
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

/** @return array<string, array<string, mixed>> */
function definitions(string $file): array
{
    /** @var array{'$defs': array<string, array<string, mixed>>} $schema */
    $schema = json_decode((string) file_get_contents(Contract::root()."/contract/v1/{$file}.schema.json"), true, flags: JSON_THROW_ON_ERROR);

    return $schema['$defs'];
}

/** @param array<string, mixed> $schema */
function allowsNull(array $schema): bool
{
    if (isset($schema['anyOf'])) {
        /** @var list<array<string, mixed>> $branches */
        $branches = $schema['anyOf'];

        return array_any($branches, fn (array $branch): bool => allowsNull($branch));
    }

    // A property with no type takes any value.
    return in_array('null', (array) ($schema['type'] ?? (isset($schema['$ref']) || isset($schema['const']) ? [] : 'null')), true);
}
