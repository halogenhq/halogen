<?php

declare(strict_types=1);

use App\Models\Category;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$category = new Columns(Category::class);

// #region tables/tree/max-depth
$twoLevels = Table::make([TextColumn::make($category->name)])
    ->withoutPagination()
    ->defaultSort($category->position)
    ->tree($category->parent)
    ->maxDepth(2)
    ->reorderable($category->position);
// #endregion tables/tree/max-depth

return ['tables/tree/max-depth' => $twoLevels];
