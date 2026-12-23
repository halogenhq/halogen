<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Http\ListTables;
use Halogen\Http\ResourceSchema;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\PhoneFormat;
use Halogen\Table\TextColumn;
use Halogen\Tests\Parity\Corpus;
use Halogen\Tests\Parity\Declarations;
use Halogen\Tests\Parity\Post;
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
})->with(array_values(array_diff(Corpus::files(), array_keys(Declarations::resources()), array_column(Corpus::missing(), 'file')))); // A relation needs the application, which starts after the data sets.

it('builds the forms of a file whose other cases wait', function (string $file) {
    foreach (Declarations::partialForms()[$file] as $case => $form) {
        expect(Corpus::differences(Corpus::cases($file)[$case]['form'], Corpus::form($form)))->toBe([]);
    }
})->with(array_keys(Declarations::partialForms()));

it('builds the lists of the corpus', function (string $file) {
    // The corpus names the record's title and lays the cards out as those of a resource without one. The icons' drawings are no builder's.
    $resources = array_map(
        fn ($resource) => [...array_diff_key(Corpus::decode(app(ResourceSchema::class)->of($resource, [], app(ListTables::class)->of($resource))), ['iconNodes' => true]), 'recordTitleAttribute' => 'title'],
        Declarations::resources()[$file],
    );

    expect(driftFrom($file, 'resource', $resources))->toBe([]);
})->with(array_keys(Declarations::resources()));

it('names a code and calls a phone number in a text column', function () {
    $post = new Columns(Post::class);
    $columns = [
        ['codes', 1, 1, TextColumn::make($post->category)->label('Country')->countryName()],
        ['codes', 1, 2, TextColumn::make($post->slug)->label('Time zone')->timeZoneName()],
        ['codes', 1, 3, TextColumn::make($post->status)->label('Currency')->currencyName()],
        ['phone-input', 3, 1, TextColumn::make($post->category)->label('Phone')->phone()],
        ['phone-input', 3, 2, TextColumn::make($post->slug)->label('Desk')->phone(PhoneFormat::National)],
    ];

    foreach ($columns as [$file, $case, $at, $column]) {
        $expected = (array) data_get(Corpus::cases($file), "{$case}.resource.table.columns.{$at}");
        $card = is_string($expected['card'] ?? null) ? CardRole::from($expected['card']) : Absent::Property;
        expect(Corpus::differences($expected, Corpus::decode($column->toSchema($card))))->toBe([]);
    }
});
