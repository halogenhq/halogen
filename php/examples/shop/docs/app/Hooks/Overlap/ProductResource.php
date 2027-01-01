<?php

declare(strict_types=1);

namespace Docs\Hooks\Overlap;

// #region resources/lifecycle-hooks/overlap
use App\Models\Category;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\ValidationException;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            Select::relationship($product->category->name)->required(),
            DateTimePicker::make($product->sale_starts_at),
            DateTimePicker::make($product->sale_ends_at),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->sortable()->searchable(),
        ]);
    }

    #[\Override]
    public function mutateBeforeCreate(array $attributes): array
    {
        $this->checkSale((new Product)->forceFill($attributes));

        return $attributes;
    }

    #[\Override]
    public function mutateBeforeSave(Model $product, array $attributes): array
    {
        // A move on a calendar sends the dates alone. The product has the rest.
        $this->checkSale((clone $product)->forceFill($attributes));

        return $attributes;
    }

    private function checkSale(Product $product): void
    {
        if ($product->sale_starts_at === null || $product->sale_ends_at === null) {
            return;
        }

        // Another sale of the category waits here until this one is saved.
        Category::query()->lockForUpdate()->find($product->category_id);
        $other = Product::query()
            ->where('category_id', $product->category_id)
            ->whereKeyNot($product->id)
            ->where('sale_starts_at', '<', $product->sale_ends_at)
            ->where('sale_ends_at', '>', $product->sale_starts_at)
            ->lockForUpdate()
            ->first();
        if ($other !== null) {
            throw ValidationException::withMessages(['sale_starts_at' => "{$other->name} is on sale then."]);
        }
    }
}
// #endregion resources/lifecycle-hooks/overlap
