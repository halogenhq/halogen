<?php

declare(strict_types=1);

namespace App\Admin\Items;

// #region forms/repeater/builder-2
use App\Models\Product;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\Select;
use Halogen\Form\TextInput;

final readonly class ProductBlock implements Input
{
    public function __construct(public int $product_id, public ?string $note = null) {}

    /**
     * @param  Columns<self>  $block
     * @return list<Field>
     */
    public static function fields(Columns $block): array
    {
        return [
            Select::records($block->product_id, Product::class, fn (Columns $product) => $product->name)
                ->label('Product')
                ->required(),
            TextInput::make($block->note)->nullable(),
        ];
    }
}
// #endregion forms/repeater/builder-2
