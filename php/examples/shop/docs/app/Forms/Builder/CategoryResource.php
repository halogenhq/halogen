<?php

declare(strict_types=1);

namespace Docs\Forms\Builder;

// #region forms/repeater/builder-1
use App\Admin\Items\BannerBlock;
use App\Admin\Items\ProductBlock;
use App\Admin\Items\TextBlock;
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    protected string $model = Category::class;

    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            Builder::make($category->page)->blocks([
                BuilderBlock::make('banner', BannerBlock::class, BannerBlock::fields(...)),
                BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
                BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
            ]),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name),
        ]);
    }
}
// #endregion forms/repeater/builder-1
