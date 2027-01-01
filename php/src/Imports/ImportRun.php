<?php

declare(strict_types=1);

namespace Halogen\Imports;

use Halogen\Support\StoredName;
use Halogen\Transfers\Origin;
use Illuminate\Database\Eloquent\Model;

/**
 * An import that the queue writes.
 *
 * @internal
 */
final readonly class ImportRun
{
    /**
     * @param  class-string<\Halogen\Resource<Model>>  $resource  The one whose records it writes, for the events.
     * @param  list<string>  $header
     * @param  array<string, int>  $positions  Where each column is in a row, by name.
     * @param  list<int>  $sensitive  The places of the columns that the file of the failed rows leaves out.
     * @param  int<1, max>  $chunkSize
     * @param  array<string, mixed>  $options
     */
    public function __construct(
        public string $id,
        public Origin $origin,
        public string $slug,
        public string $resource,
        public array $header,
        public array $positions,
        public array $sensitive,
        public int $rows,
        public int $chunkSize,
        public array $options,
        public ?string $disk,
    ) {}

    public function parts(): string
    {
        return "{$this->origin->directory()}/imports/{$this->id}";
    }

    /** Where the run itself is, for another try. */
    public static function manifest(Origin $origin, string $id): string
    {
        return "{$origin->directory()}/imports/{$id}/run";
    }

    /** What one import of a user's into a list at a time holds. */
    public static function lock(Origin $origin): string
    {
        return StoredName::key('halogen.imports.turn', $origin->directory());
    }

    public function chunk(int $at): string
    {
        return "{$this->parts()}/{$at}.json";
    }

    public function chunks(): int
    {
        return (int) ceil($this->rows / $this->chunkSize);
    }

    public static function failures(Origin $origin, string $id): string
    {
        return "{$origin->directory()}/{$id}-failures.csv";
    }
}
