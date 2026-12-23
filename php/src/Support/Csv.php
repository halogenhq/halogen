<?php

declare(strict_types=1);

namespace Halogen\Support;

use RuntimeException;

/** @internal */
final class Csv
{
    // Without it, a spreadsheet doesn't read the file as UTF-8.
    public const string BOM = "\u{FEFF}";

    /**
     * @param  resource  $to
     * @param  list<string>  $cells
     */
    public static function write(mixed $to, array $cells): void
    {
        if (@fputcsv($to, $cells, escape: '', eol: "\r\n") === false) {
            throw new RuntimeException('The CSV file could not be written.');
        }
    }

    /**
     * A small file, each of its cells kept from running as a formula.
     *
     * @param  list<list<string>>  $rows
     */
    public static function text(array $rows): string
    {
        $file = fopen('php://memory', 'w+') ?: throw new RuntimeException('PHP has no memory left for a file.');
        fwrite($file, self::BOM);
        foreach ($rows as $cells) {
            self::write($file, array_map(self::protect(...), $cells));
        }
        rewind($file);

        return (string) stream_get_contents($file);
    }

    /** A cell that a spreadsheet would run as a formula follows a single quote. A number such as -5 stays one. */
    public static function protect(string $cell): string
    {
        $isFormula = preg_match('/^[=+\-@\t\r]/', $cell) === 1 && preg_match('/^[+-](\d+\.?\d*|\.\d+)(e[+-]?\d+)?$/iD', $cell) !== 1;

        return $isFormula ? "'{$cell}" : $cell;
    }
}
