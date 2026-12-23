<?php

declare(strict_types=1);

namespace Docs\Repeaters\Guides;

use App\Models\Category;
use App\Models\Product;
use Docs\Models\Carousel;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\MorphToSelect;
use Halogen\Form\MorphType;
use Halogen\Form\Repeater;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Carousel> */
final class CarouselResource extends Resource
{
    protected string $model = Carousel::class;

    public function recordTitle(Columns $carousel): Column
    {
        return $carousel->name;
    }

    public function form(Columns $carousel): Form
    {
        return Form::make([
            // #region forms/relationship-select/morph-to-select-carousel-form
            Repeater::hasMany($carousel->slides, fn (Columns $slide): array => [
                TextInput::make($slide->heading)->required()->maxLength(80),
                MorphToSelect::make($slide->target, [
                    MorphType::make(Product::class, fn (Columns $product) => $product->name),
                    MorphType::make(Category::class, fn (Columns $category) => $category->name),
                ])->required(),
            ]),
            // #endregion forms/relationship-select/morph-to-select-carousel-form
        ]);
    }

    public function table(Columns $carousel): Table
    {
        return Table::make([TextColumn::make($carousel->name)]);
    }
}
