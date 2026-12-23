<?php

declare(strict_types=1);

use Halogen\Http\ListTables;
use Halogen\Http\ResourceSchema;
use Halogen\Tests\Parity\Corpus;
use Halogen\Tests\Parity\Declarations;
use Halogen\Tests\TestCase;

uses(TestCase::class);

/**
 * What the builders give each case of a corpus file, after its accepted differences.
 *
 * @param  list<array<array-key, mixed>>  $built
 * @return array<string, array{expected: mixed, built: mixed}>
 */
function driftFrom(string $file, string $part, array $built): array
{
    $expected = array_map(fn (array $case): mixed => $case[$part], Corpus::cases($file));
    $differences = Corpus::differences($expected, $built);
    foreach (Corpus::accepted() as $accepted) {
        foreach ($accepted['file'] === $file ? $accepted['replace'] : [] as $pointer => $value) {
            // The pointers start at a case, whose part is what the builders give.
            $at = (string) preg_replace("#^/(\d+)/{$part}#", '/$1', $pointer);
            expect($differences)->toHaveKey($at)->and($differences[$at]['built'])->toEqual($value);
            unset($differences[$at]);
        }
    }

    return $differences;
}

it('builds each corpus file, or lists the phase that will', function () {
    $built = array_keys([...Declarations::forms(), ...Declarations::resources()]);
    $missing = array_column(Corpus::missing(), 'file');

    expect(collect([...$built, ...$missing])->sort()->values()->all())->toBe(collect(Corpus::files())->sort()->values()->all())
        ->and(array_filter(Corpus::missing(), fn (array $entry): bool => preg_match('/^P\d+$/', $entry['phase']) !== 1))->toBe([]);
});

it('accepts a difference only with a note, in a file that it builds', function () {
    $built = array_keys([...Declarations::forms(), ...Declarations::resources()]);

    expect(array_filter(Corpus::accepted(), fn (array $entry): bool => trim($entry['note']) === '' || ! in_array($entry['file'], $built, true)))->toBe([]);
});

it('builds the forms of the corpus', function (string $file) {
    $forms = array_map(Corpus::form(...), Declarations::forms()[$file]);

    expect(driftFrom($file, 'form', $forms))->toBe([]);
})->with(array_keys(Declarations::forms()));

it('builds the lists of the corpus', function (string $file) {
    // The corpus names the record's title and lays the cards out as those of a resource without one.
    $resources = array_map(
        fn ($resource) => [...Corpus::decode(app(ResourceSchema::class)->of($resource, [], app(ListTables::class)->of($resource))), 'recordTitleAttribute' => 'title'],
        Declarations::resources()[$file],
    );

    expect(driftFrom($file, 'resource', $resources))->toBe([]);
})->with(array_keys(Declarations::resources()));
