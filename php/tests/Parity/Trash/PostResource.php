<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Trash;

use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\FiltersLayout;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TrashedFilter;

/** @extends \Halogen\Resource<Post> */
final class PostResource extends Resource
{
    protected string $model = Post::class;

    public function hasStickyFormActions(): bool
    {
        return false;
    }

    /** @param Closure(Table): Table $table */
    public function __construct(private readonly Closure $table) {}

    public function form(Columns $post): Form
    {
        return Form::make([]);
    }

    public function table(Columns $post): Table
    {
        return ($this->table)(Table::make([TextColumn::make($post->title)])->recordActions([])->toolbarActions([])->filters([TrashedFilter::make()])->filtersLayout(FiltersLayout::AboveContent));
    }
}
