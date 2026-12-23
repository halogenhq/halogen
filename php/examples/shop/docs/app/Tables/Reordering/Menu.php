<?php

declare(strict_types=1);

namespace Docs\Tables\Reordering;

// #region tables/reordering/5
use App\Models\Category;
use Illuminate\Database\Eloquent\Collection;

final class Menu
{
    /** @return Collection<int, Category> */
    public function categories(): Collection
    {
        return Category::query()->orderBy('position')->get();
    }
}
// #endregion tables/reordering/5
