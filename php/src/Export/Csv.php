<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\Support\Csv as File;

final readonly class Csv implements Format
{
    public function id(): string
    {
        return 'csv';
    }

    public function label(): ?string
    {
        return null;
    }

    public function extension(): string
    {
        return 'csv';
    }

    public function contentType(): string
    {
        return 'text/csv; charset=utf-8';
    }

    public function isStreamed(): bool
    {
        return true;
    }

    public function write(mixed $to, array $header, iterable $rows): void
    {
        fwrite($to, File::BOM);
        File::write($to, self::texts($header));
        foreach ($rows as $cells) {
            File::write($to, self::texts($cells));
        }
    }

    /**
     * @param  list<Cell>  $cells
     * @return list<string>
     */
    private static function texts(array $cells): array
    {
        return array_map(fn (Cell $cell): string => $cell->safeText(), $cells);
    }
}
