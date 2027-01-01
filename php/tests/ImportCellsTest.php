<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\TextInput;
use Halogen\Imports\FieldCell;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\ImportedFile;
use Halogen\Imports\Importer;
use Halogen\Imports\OfferedColumn;
use Halogen\Imports\RefusedRow;
use Halogen\Imports\SensitiveTexts;
use Halogen\Schema\Component;
use Halogen\Support\Csv;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Contract\Reader;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\TestCase;
use Illuminate\Http\UploadedFile;
use Illuminate\Validation\ValidationException;

uses(TestCase::class);

/** @return array{timezone: string, headers: list<array<string, mixed>>, booleans: list<array{cell: string, reads: ?bool}>, cells: list<array{name: string, field: array<string, mixed>, cell: string, reads?: string, refused?: string}>, pairs: list<array{name: string, cell: string, reads: array<array-key, mixed>|string}>} */
function importVectors(): array
{
    /** @var array{timezone: string, headers: list<array<string, mixed>>, booleans: list<array{cell: string, reads: ?bool}>, cells: list<array{name: string, field: array<string, mixed>, cell: string, reads?: string, refused?: string}>, pairs: list<array{name: string, cell: string, reads: array<array-key, mixed>|string}>} */
    return json_decode((string) file_get_contents(Contract::root().'/conformance/vectors/imports.json'), true, flags: JSON_THROW_ON_ERROR);
}

it('maps a header as every language maps it', function (array $case) {
    /** @var array{header: list<string>, column: array{name: string, label: string, guesses?: list<string>}, chosen?: string, reads: int|string|null} $case */
    $source = (new Columns(Article::class))->title;
    $column = ImportColumn::make($source)->label($case['column']['label'])->guess(...$case['column']['guesses'] ?? []);
    $file = ImportedFile::read(UploadedFile::fake()->createWithContent('rows.csv', Csv::text([$case['header'], array_fill(0, count($case['header']), 'a')])), Importer::make([$column]));
    $map = fn (): array => $file->map([new OfferedColumn($column, TextInput::make($source))], isset($case['chosen']) ? [$case['column']['name'] => $case['chosen']] : []);

    $case['reads'] === 'repeated'
        ? expect($map)->toThrow(ValidationException::class)
        : expect($map())->toBe($case['reads'] === null ? [] : [$case['column']['name'] => $case['reads']]);
})->with(fn (): array => array_map(fn (array $case): array => [$case], array_column(importVectors()['headers'], null, 'name')));

it('reads a cell as every language reads it', function (array $case) {
    /** @var array{field: array{component: string}, cell: string, reads?: string, refused?: string} $case */
    /** @var Component $field */
    $field = Reader::read($case['field']['component'], json_decode((string) json_encode($case['field'])));
    $cell = new FieldCell($field, importVectors()['timezone'], 'Value');

    isset($case['refused'])
        ? expect(fn () => $cell->read($case['cell']))->toThrow(RefusedRow::class)
        : expect($cell->read($case['cell']))->toBe($case['reads'] ?? null);
})->with(fn (): array => array_map(fn (array $case): array => [$case], array_column(importVectors()['cells'], null, 'name')));

it('reads the pairs of a key-value field as every language reads them', function (array $case) {
    /** @var array{cell: string, reads: array<array-key, mixed>|string} $case */
    expect(FieldCell::pairs($case['cell']))->toBe($case['reads']);
})->with(fn (): array => array_map(fn (array $case): array => [$case], array_column(importVectors()['pairs'], null, 'name')));

it('leaves out of a reason what a sensitive column holds', function (string $reason, string $concealed) {
    $article = new Columns(Article::class);
    $sensitive = new SensitiveTexts;
    $amount = new FieldCell(TextInput::make($article->title)->money('USD')->minorUnits()->importedAs(), 'UTC', 'Reads');
    $sensitive->add(...$amount->spellings('12.50'));
    $sensitive->add(...new FieldCell(DateTimePicker::make($article->printed_at)->importedAs(), 'UTC', 'Published')->spellings('2026-12-07 16:05Z'));
    $sensitive->add('go', 'rust', '');

    expect($sensitive->conceal($reason))->toBe($concealed);
})->with([
    ['"12.50" in the Reads column isn\'t an amount', '"•••" in the Reads column isn\'t an amount'],
    ['It must be more than 12.50 USD.', 'It must be more than •••.'],
    ['It must be more than 1250, or 12.5.', 'It must be more than •••, or •••.'],
    ['2026-12-07 can\'t be picked.', '••• can\'t be picked.'],
    ['rust is taken, and Ann keeps 112.50 rusty tags.', '••• is taken, and Ann keeps 112.50 rusty tags.'],
]);

it('reads a boolean by the words that every language takes', function () {
    foreach (importVectors()['booleans'] as $case) {
        expect(FieldCell::boolean($case['cell']))->toBe($case['reads'] ?? $case['cell']);
    }
});
