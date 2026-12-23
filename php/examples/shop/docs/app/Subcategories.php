<?php

declare(strict_types=1);

namespace Docs;

use App\Models\Category;

final class Subcategories
{
    // #region forms/expressions/dependent-options-2
    /** @return array<int, string> */
    public static function under(string $parent): array
    {
        return Category::query()
            ->where('parent_id', $parent)
            ->orderBy('name')
            ->get()
            ->mapWithKeys(fn (Category $category): array => [$category->id => $category->name])
            ->all();
    }
    // #endregion forms/expressions/dependent-options-2
}
