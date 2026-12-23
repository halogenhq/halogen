<?php

declare(strict_types=1);

namespace Halogen\Runs;

use Halogen\Action\ActionKind;
use Halogen\Support\StoredName;
use Halogen\Transfers\Origin;

/**
 * A run of a queued action, as its jobs and the callback of their batch keep it. What the user typed is in the jobs alone,
 * whose payload is encrypted.
 *
 * @internal
 */
final readonly class ActionRun
{
    /** How long the cache keeps a run. */
    public const int LIFETIME = 86_400;

    /**
     * @param  string  $slug  Of the resource, the relation or the page that the action is on, whatever record it is under.
     * @param  string  $action  With its parent's name, for one of a modal's footer.
     * @param  int<1, max>  $chunkSize
     * @param  bool  $isTogether  Whether one transaction holds all of its records.
     */
    public function __construct(
        public string $id,
        public Origin $origin,
        public string $slug,
        public string $action,
        public ActionKind $kind,
        public string $label,
        public ?string $successTitle,
        public ?string $failureTitle,
        public int $records,
        public int $chunkSize,
        public bool $isTogether,
        public bool $isExclusive,
    ) {}

    public function name(): string
    {
        return self::nameOf($this->slug, $this->action);
    }

    public static function nameOf(string $slug, string $action): string
    {
        return StoredName::of("halogen.action.{$slug}.{$action}");
    }

    public function chunks(): int
    {
        return max(1, (int) ceil($this->records / $this->chunkSize));
    }

    public function recordsOf(int $chunk): int
    {
        return min($this->chunkSize, $this->records - $chunk * $this->chunkSize);
    }

    /** What one run of the action at a time holds, in its panel and tenant. */
    public function lock(): string
    {
        return StoredName::key('halogen.queued-run.lock', $this->origin->panel, $this->origin->tenant ?? '', $this->name());
    }
}
