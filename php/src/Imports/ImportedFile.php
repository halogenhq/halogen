<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Halogen\Http\Catalog;
use Illuminate\Http\UploadedFile;
use Illuminate\Validation\ValidationException;

/**
 * An uploaded file's header and rows, within the import's limits.
 *
 * @internal
 */
final readonly class ImportedFile
{
    private const int MAX_COLUMNS = 200;

    private const int MAX_CELL_BYTES = 32 * 1024;

    /**
     * @param  list<string>  $header
     * @param  non-empty-list<list<string>>  $rows
     */
    private function __construct(public array $header, public array $rows) {}

    /** @throws ValidationException */
    public static function read(mixed $file, Importer $importer): self
    {
        if (! $file instanceof UploadedFile || ! $file->isValid()) {
            throw $file instanceof UploadedFile && in_array($file->getError(), [UPLOAD_ERR_INI_SIZE, UPLOAD_ERR_FORM_SIZE], true)
                ? RefusedFile::because('too_large', ['max' => max(1, $importer->maxBytes >> 20)])
                : RefusedFile::because('unreadable');
        }
        if ($file->getSize() > $importer->maxBytes) {
            throw RefusedFile::because('too_large', ['max' => max(1, $importer->maxBytes >> 20)]);
        }
        $bytes = $file->getContent();
        $isWorkbook = str_starts_with($bytes, "PK\x03\x04");
        // Any other program's file, whose text would be one cell of noise.
        if (! $isWorkbook && str_contains($bytes, "\0") && ! str_starts_with($bytes, "\xFF\xFE") && ! str_starts_with($bytes, "\xFE\xFF")) {
            throw RefusedFile::because('unreadable');
        }
        $rows = [];
        $read = $isWorkbook ? WorkbookRows::of($file->getPathname(), $importer->maxBytes, self::MAX_COLUMNS) : CsvRows::of($bytes, $importer->headerOffset, self::MAX_COLUMNS, $importer->csvEncoding);
        foreach ($read as $cells) {
            if (array_any($cells, fn (string $cell): bool => strlen($cell) > self::MAX_CELL_BYTES)) {
                throw RefusedFile::because('cell_too_long', ['row' => count($rows) + 1]);
            }
            if (trim(implode('', $cells)) === '') {
                continue;
            }
            if (count($rows) > $importer->headerOffset + $importer->maxRows) {
                throw RefusedFile::because('too_many_rows', ['max' => $importer->maxRows]);
            }
            $rows[] = $cells;
        }
        $rows = array_slice($rows, $importer->headerOffset);
        $header = array_shift($rows);

        return $header === null || $rows === [] ? throw RefusedFile::because('empty') : new self($header, $rows);
    }

    /**
     * Where each of the import's columns is in a row, by name.
     *
     * @param  list<OfferedColumn>  $columns
     * @param  array<mixed>  $mapping  The header that the user chose for each, or null for none.
     * @return array<string, int>
     *
     * @throws ValidationException
     */
    public function map(array $columns, array $mapping): array
    {
        $header = array_map(trim(...), $this->header);
        $folded = array_map(mb_strtolower(...), $header);
        $positions = $refused = [];
        foreach ($columns as $column) {
            $chosen = $mapping[$column->name] ?? null;
            $at = array_key_exists($column->name, $mapping)
                ? (is_string($chosen) && trim($chosen) !== '' ? array_search(trim($chosen), $header, true) : false)
                : array_find_key($folded, fn (string $title): bool => in_array($title, $column->titles(), true));
            if (is_int($at) && count(array_keys($header, $header[$at], true)) > 1) {
                $refused["mapping.{$column->name}"] = Catalog::current()->message('imports.mapping.repeated', ['header' => $header[$at]]);
            } elseif (is_int($at)) {
                $positions[$column->name] = $at;
            } elseif ($column->isRequired()) {
                $refused["mapping.{$column->name}"] = $column->required();
            }
        }

        return $refused === [] ? $positions : throw ValidationException::withMessages($refused);
    }
}
