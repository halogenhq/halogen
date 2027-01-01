<?php

declare(strict_types=1);

use Halogen\Imports\CsvEncoding;
use Halogen\Imports\CsvRows;
use Halogen\Support\Csv;
use Halogen\Tests\TestCase;
use Illuminate\Validation\ValidationException;

uses(TestCase::class);

it('reads a file as every language reads it', function (string $text, int $headerOffset, ?array $rows) {
    $read = fn (): array => array_values(array_filter(
        iterator_to_array(CsvRows::of($text, $headerOffset, 10), false),
        fn (array $cells): bool => trim(implode('', $cells)) !== '',
    ));

    $rows === null
        ? expect($read)->toThrow(ValidationException::class)
        : expect($read())->toBe($rows);
})->with(function () {
    /** @var array{cases: non-empty-list<array{name: string, text: string, headerOffset?: int, rows: list<list<string>>|null}>} $vector */
    $vector = json_decode((string) file_get_contents(dirname(__DIR__, 2).'/conformance/vectors/csv-files.json'), true, flags: JSON_THROW_ON_ERROR);
    foreach ($vector['cases'] as $case) {
        yield $case['name'] => [$case['text'], $case['headerOffset'] ?? 0, $case['rows']];
    }
});

it('reads a cell that an export wrote as its text', function (string $text, string $written) {
    expect(Csv::protect($text))->toBe($written);
    if ($text !== '') {
        $read = iterator_to_array(CsvRows::of(Csv::text([['Cell'], [$text]]), 0, 10), false);
        expect($read[1])->toBe([$text]);
    }
})->with(function () {
    /** @var array{cases: non-empty-list<array{text: string, written: string}>} $vector */
    $vector = json_decode((string) file_get_contents(dirname(__DIR__, 2).'/conformance/vectors/csv-cells.json'), true, flags: JSON_THROW_ON_ERROR);
    foreach ($vector['cases'] as $case) {
        yield (string) json_encode($case['text']) => [$case['text'], $case['written']];
    }
});

it('decodes a file as every language decodes it', function (?string $encoding, string $bytes, ?string $text) {
    $read = fn (): array => iterator_to_array(CsvRows::of((string) hex2bin($bytes), 0, 10, $encoding), false);

    expect($encoding === null || CsvEncoding::isKnown($encoding))->toBeTrue();
    $text === null
        ? expect($read)->toThrow(ValidationException::class)
        : expect($read())->toBe([[$text]]);
})->with(function () {
    $vector = csvEncodings();
    foreach ($vector['encodings'] as $case) {
        yield $case['name'] => [$case['name'], $case['bytes'], $case['text']];
    }
    foreach ($vector['files'] as $case) {
        yield $case['name'] => [$case['csvEncoding'] ?? null, $case['bytes'], $case['text']];
    }
});

it('knows no other encoding', function () {
    expect(array_filter(csvEncodings()['refused'], CsvEncoding::isKnown(...)))->toBe([]);
});

/** @return array{encodings: non-empty-list<array{name: string, bytes: string, text: string}>, refused: non-empty-list<string>, files: non-empty-list<array{name: string, csvEncoding?: string, bytes: string, text: string|null}>} */
function csvEncodings(): array
{
    /** @var array{encodings: non-empty-list<array{name: string, bytes: string, text: string}>, refused: non-empty-list<string>, files: non-empty-list<array{name: string, csvEncoding?: string, bytes: string, text: string|null}>} */
    return json_decode((string) file_get_contents(dirname(__DIR__, 2).'/conformance/vectors/csv-encodings.json'), true, flags: JSON_THROW_ON_ERROR);
}
