<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Schema\Operation;
use Illuminate\Support\Arr;

/** The table of a relation manager, with the form of its modal, as a page of its owner holds them. */
final readonly class RelatedTable
{
    use AssertsForm;
    use AssertsTable;

    /** @param array<mixed> $props */
    public function __construct(private string $relation, private array $props) {}

    /** A prop of the manager by its path, such as `records.total`. */
    public function prop(string $path): mixed
    {
        return Arr::get($this->props, $path);
    }

    protected function table(): array
    {
        return $this->props;
    }

    protected function form(): ReadForm
    {
        return new ReadForm(Arr::wrap($this->prop('resource.form.components')), Operation::Create->value, null);
    }

    protected function describe(): string
    {
        return "The table of [{$this->relation}]";
    }
}
