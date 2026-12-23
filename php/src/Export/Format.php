<?php

declare(strict_types=1);

namespace Halogen\Export;

/** A kind of file that an export writes. Implement it for one of your own. */
interface Format
{
    /** Its ID on the wire, in kebab case. */
    public function id(): string;

    /** What the dialog calls it, or null for `csv` and `xlsx`, which the panel names. */
    public function label(): ?string;

    /** Of the file, without its dot. */
    public function extension(): string;

    public function contentType(): string;

    /** Whether the browser downloads the file as it is written. A queue writes any other. */
    public function isStreamed(): bool;

    /**
     * @param  resource  $to
     * @param  list<ExportedColumn>  $columns
     * @param  iterable<list<Cell>>  $rows
     */
    public function write(mixed $to, array $columns, iterable $rows): void;
}
