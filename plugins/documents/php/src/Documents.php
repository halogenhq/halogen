<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Cluster;
use Halogen\Panel;
use Halogen\Plugin;
use LogicException;

/**
 * The application's documents in the panel, and the Documents page over the files that it keeps. The application's gate says
 * who sees the page, as `viewDocuments`, and who emails and deletes there, as `manageDocuments`.
 */
final class Documents implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    /** @var array<string, class-string<Document<*>>> By ID. */
    private array $documents = [];

    public static function make(): self
    {
        return new self;
    }

    /**
     * Names the documents on the Documents page, which then emails them, and has `halogen:prune` apply their retention.
     *
     * @param  list<class-string<Document<*>>>  $documents
     */
    public function documents(array $documents): self
    {
        foreach ($documents as $document) {
            $id = app($document)->id();
            if (isset($this->documents[$id])) {
                throw new LogicException("documents(): {$this->documents[$id]} and {$document} have the ID [{$id}]. Give one an id() of its own.");
            }
            $this->documents[$id] = $document;
        }

        return $this;
    }

    /** @param class-string<Cluster> $cluster Holds the page. */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    public function id(): string
    {
        return 'documents';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->resources([DocumentResource::class])->onPrune('documents', function (): int {
            $deleted = 0;
            foreach ($this->all() as $id => $document) {
                $retention = $document->defined()->retention;
                $deleted += $retention === null ? 0 : app(KeptDocuments::class)->prune($id, $retention);
            }

            return $deleted;
        });
    }

    /** @return Document<*>|null */
    public function document(string $id): ?Document
    {
        return isset($this->documents[$id]) ? app($this->documents[$id]) : null;
    }

    /** @return array<string, Document<*>> */
    public function all(): array
    {
        return array_map(fn (string $document): Document => app($document), $this->documents);
    }
}
