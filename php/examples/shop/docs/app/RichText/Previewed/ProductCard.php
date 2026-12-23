<?php

declare(strict_types=1);

namespace Docs\RichText\Previewed;

use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\RichContent\CustomBlock;
use Halogen\Schema\Icon;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Support\HtmlString;

/** A card that suggests another product of the catalog. */
final readonly class ProductCard extends CustomBlock
{
    public function __construct(public int $product_id) {}

    public static function id(): string
    {
        return 'product-card';
    }

    public static function label(): string
    {
        return 'Product card';
    }

    public static function icon(): Icon
    {
        return Icon::Package;
    }

    public static function form(Columns $block): Form
    {
        $active = Product::query()->where('status', ProductStatus::Active)->orderBy('name')->get();

        return Form::make([
            Select::make($block->product_id)
                ->label('Product')
                ->options($active->mapWithKeys(fn (Product $product): array => [$product->id => $product->name])->all())
                ->searchable()
                ->required(),
        ]);
    }

    /** Nothing once the product is deleted. */
    public function render(): Htmlable
    {
        $product = Product::query()->find($this->product_id);

        return new HtmlString($product === null ? '' : view('blocks.product-card', ['product' => $product])->render());
    }

    // #region forms/rich-editor/block-preview
    public function preview(): Htmlable
    {
        $name = Product::query()->find($this->product_id)?->name;

        return new HtmlString(view('blocks.product-card-preview', ['name' => $name])->render());
    }
    // #endregion forms/rich-editor/block-preview
}
