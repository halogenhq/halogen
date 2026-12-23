<?php

declare(strict_types=1);

// #region tables/reordering/3
use App\Models\Category;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$category = new Columns(Category::class);

$countingDown = Table::make([TextColumn::make($category->name)])
    ->withoutPagination()
    ->defaultSort($category->position, SortDirection::Descending)
    ->reorderable($category->position);
// #endregion tables/reordering/3

return ['tables/reordering/3' => $countingDown];
