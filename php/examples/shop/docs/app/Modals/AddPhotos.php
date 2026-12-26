<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/4
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Schema\Icon;

/** @extends Action<Product, AddPhotosInput> */
final class AddPhotos extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::ImagePlus)->schema(AddPhotosInput::class, fn (Columns $input): array => [
            FileUpload::make($input->photos)
                ->image()
                ->disk('public')
                ->directory('products')
                ->required()
                ->maxFiles(8),
        ]);
    }

    public function handle(Product $product, AddPhotosInput $input): ActionResult
    {
        $product->forceFill(['images' => [...$product->images ?? [], ...$input->photos]])->save();

        return ActionResult::success('Photos added.');
    }
}
// #endregion actions/modals/4
