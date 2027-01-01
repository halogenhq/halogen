<?php

declare(strict_types=1);

namespace Docs\Imports\Categories;

use Docs\Imports;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Illuminate\Support\Str;

final class ProductResource extends Imports\ProductResource
{
    // #region resources/importing/relationship
    public function import(Columns $product): Importer
    {
        return Importer::make([
            ImportColumn::make($product->name)->requiredMapping(),
            ImportColumn::relationship($product->category->name)
                ->label('Category')
                ->fallback('Uncategorized'),
            ImportColumn::belongsToMany($product->tags->name),
        ]);
    }
    // #endregion resources/importing/relationship

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            Select::relationship($product->category->name)->required(),
            Select::belongsToMany($product->tags->name),
        ]);
    }

    #[\Override]
    public function mutateBeforeCreate(array $attributes): array
    {
        $name = $attributes['name'];
        assert(is_string($name));

        return [...$attributes, 'slug' => Str::slug($name), 'sku' => Str::upper(Str::random(8)), 'price' => '0.00'];
    }
}
