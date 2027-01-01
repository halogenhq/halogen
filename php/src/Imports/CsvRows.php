<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Generator;
use Halogen\Support\Csv;
use Illuminate\Validation\ValidationException;

/**
 * The rows of a CSV file as they are, in the encoding and with the separator that its bytes tell. `conformance/vectors/csv-files.json` has its cases.
 *
 * @internal
 */
final readonly class CsvRows
{
    private const array SEPARATORS = [',', ';', "\t", '|'];

    /**
     * @return Generator<int, list<string>>
     *
     * @throws ValidationException
     */
    public static function of(string $bytes, int $headerOffset, int $maxColumns, ?string $encoding = null): Generator
    {
        $text = self::decoded($bytes, $encoding) ?? throw RefusedFile::because('unreadable');
        $separator = self::separator($text, $headerOffset);
        $sep = preg_quote($separator, '/');
        $quoted = '/\G"((?:[^"]|"")*+)"(?='.$sep.'|\r?\n|\r?\z)/';
        $length = strlen($text);
        $row = [];
        for ($at = 0; $at < $length || $row !== [];) {
            if (($text[$at] ?? '') === '"') {
                // One that text follows, or that nothing closes, holds another cell than the file meant, which fgetcsv
                // would guess.
                if (preg_match($quoted, $text, $cell, 0, $at) !== 1) {
                    throw RefusedFile::because('unreadable');
                }
                $row[] = str_replace(['""', "\r\n"], ['"', "\n"], $cell[1]);
                $at += strlen($cell[0]);
            } else {
                $end = $at + strcspn($text, "{$separator}\n", $at);
                $cell = substr($text, $at, $end - $at);
                $row[] = ($text[$end] ?? "\n") === "\n" && str_ends_with($cell, "\r") ? substr($cell, 0, -1) : $cell;
                $at = $end;
            }
            if (count($row) > $maxColumns) {
                throw RefusedFile::because('too_many_columns', ['max' => $maxColumns]);
            }
            if (($text[$at] ?? '') === $separator) {
                $at++;
                if ($at < $length) {
                    continue;
                }
                $row[] = '';
            }
            yield array_map(Csv::unprotect(...), $row);
            $row = [];
            $at += ($text[$at] ?? '') === "\r" ? 2 : 1;
        }
    }

    /** @param string|null $encoding Of a file that isn't UTF-8 or UTF-16, or null for Windows-1252. */
    private static function decoded(string $bytes, ?string $encoding): ?string
    {
        return match (true) {
            str_starts_with($bytes, "\xEF\xBB\xBF") => mb_scrub(substr($bytes, 3), 'UTF-8'),
            str_starts_with($bytes, "\xFF\xFE") => mb_convert_encoding(substr($bytes, 2), 'UTF-8', 'UTF-16LE'),
            str_starts_with($bytes, "\xFE\xFF") => mb_convert_encoding(substr($bytes, 2), 'UTF-8', 'UTF-16BE'),
            mb_check_encoding($bytes, 'UTF-8') => $bytes,
            $encoding !== null => CsvEncoding::decode($encoding, $bytes),
            default => mb_convert_encoding($bytes, 'UTF-8', 'Windows-1252'),
        };
    }

    /** The one that the header has the most of outside its quotes. */
    private static function separator(string $text, int $headerOffset): string
    {
        $start = (string) preg_replace('/(?<![^,;\t|\n])"(?:[^"]|"")*+"/', '', substr($text, 0, 1024 * 1024));
        $lines = array_values(array_filter(explode("\n", $start), fn (string $line): bool => trim($line) !== ''));
        $counts = array_map(fn (string $separator): int => substr_count($lines[$headerOffset] ?? '', $separator), self::SEPARATORS);

        return self::SEPARATORS[(int) array_search(max($counts), $counts, true)];
    }
}
