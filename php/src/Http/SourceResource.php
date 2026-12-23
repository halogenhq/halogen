<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Stores\StorePages;
use Halogen\Table\Table;
use Halogen\Table\TableSource;
use Illuminate\Database\Eloquent\Model;

/**
 * The source of a page's table as what shows a list takes a resource. The page's own abilities open it.
 *
 * @internal
 *
 * @extends \Halogen\Resource<Model>
 */
final class SourceResource extends Resource
{
    /** @param TableSource<Model> $source */
    public function __construct(public readonly PageResource $page, public readonly TableSource $source)
    {
        $this->model = $source->model();
    }

    public function slug(): string
    {
        return $this->page->slug();
    }

    public function cluster(): ?string
    {
        return $this->page->cluster();
    }

    public function form(Columns $columns): Form
    {
        return Form::make([]);
    }

    public function table(Columns $columns): Table
    {
        return $this->source->resolveTable();
    }

    /** @return TableSource<Model> */
    public function recordStore(): TableSource
    {
        return $this->source;
    }

    /** @return list<string> What the table asks that the source can't answer. */
    public function problems(): array
    {
        $table = $this->resolveTable();

        return [...$table->sourceProblems(), ...(new StorePages($this->source))->problems($table)];
    }
}
