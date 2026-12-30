<?php

declare(strict_types=1);

namespace Halogen\Records;

use Closure;
use Halogen\Ai\Program;
use Halogen\Ai\ProgramAccess;
use Halogen\Ai\ProgramOperation;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Entries\Entry;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Resource;
use Halogen\ResourceWithoutPages;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Table\ImageColumn;
use Illuminate\Database\Eloquent\Model;

/**
 * A resource as a program has it: without the columns that the resource withholds from programs.
 *
 * @internal
 */
final readonly class Exposed
{
    /** @var \Halogen\Resource<Model> */
    public Resource $resource;

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Program|null  $program  Null where nobody asks, as for the API's document.
     * @param  string|null  $address  Where the API has the records, under each of which it serves the record's files. Null for a program that reads none by its address.
     */
    public function __construct(Resource $resource, public ProgramAccess $access, public ?Program $program = null, public ?string $address = null)
    {
        $this->resource = $resource->withholding($access->withheld);
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function on(Resource $resource): self
    {
        return new self($resource, $this->access, $this->program, $this->address);
    }

    public function addressOf(Model $record): string
    {
        return $this->address.'/'.rawurlencode(ProgramRecords::key($record));
    }

    /** Whether the token takes the operation, whatever the policy says. */
    public function grants(ProgramOperation $operation): bool
    {
        return $this->access->opens($operation) && $this->program !== null && $this->program->grant->covers($operation->scope(), $this->resource->slug());
    }

    public function neededScope(ProgramOperation $operation): string
    {
        return $this->program?->grant->needed($operation->scope(), $this->resource->slug()) ?? $operation->scope()->value;
    }

    public function isVersioned(): bool
    {
        return $this->resource->hasVersionCheck();
    }

    /**
     * The class of what a program reads of a record, where the resource says it.
     *
     * @return class-string|null
     */
    public function represented(): ?string
    {
        $of = $this->representation();

        return $of === null ? null : ProgramAccess::classReturnedBy($of);
    }

    /** @return (Closure(Model): object)|null */
    public function representation(): ?Closure
    {
        /** @var (Closure(Model): object)|null */
        return $this->access->representation ?? ($this->resource instanceof ResourceWithoutPages ? $this->resource->represent(...) : null);
    }

    /** The resource for a write of the record, whose rules may read it. */
    public function saving(?Model $record): self
    {
        return $this->resource instanceof ResourceWithoutPages ? $this->on($this->resource->saving($record)) : $this;
    }

    /**
     * Whether a program may have what the column shows: nothing that a withheld column may be behind, and a private file only
     * by its address.
     */
    public function tellsColumn(Column $column): bool
    {
        return ! ($column->column instanceof Computed && $this->access->withheld !== [])
            && ! ($column instanceof ImageColumn && $column->storage()?->isPublic() === false && ($this->address === null || ! $column->column instanceof ModelColumn));
    }

    public function tellsEntry(Entry $entry): bool
    {
        return ! ($entry->column instanceof Computed && $this->access->withheld !== [])
            && ! (($entry instanceof ImageEntry || $entry instanceof FileEntry) && $entry->storage()?->isPublic() === false && $this->address === null);
    }
}
