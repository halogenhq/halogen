<?php

declare(strict_types=1);

namespace Halogen\Export;

use Halogen\Transfers\Origin;

/**
 * An export that the queue writes.
 *
 * @internal
 */
final readonly class ExportRun
{
    /** @param list<string> $columns As the request resolved them, so that each job writes the same ones. */
    public function __construct(
        public string $id,
        public Origin $origin,
        public string $slug,
        public Selection $asked,
        public array $columns,
        public string $format,
        public string $extension,
        public int $timeout,
        public ?string $disk,
    ) {}

    public function file(): string
    {
        return "{$this->origin->directory()}/{$this->id}.{$this->extension}";
    }

    /** What the jobs share until the file is whole. */
    public function parts(): string
    {
        return "{$this->origin->directory()}/{$this->id}";
    }

    /** The records of each part, which a later try of the plan reads again. */
    public function keys(): string
    {
        return "{$this->parts()}/plan/keys.jsonl";
    }

    public function part(int $at): string
    {
        return sprintf('%s/%08d.jsonl', $this->parts(), $at);
    }
}
