<?php

declare(strict_types=1);

namespace Docs\Forms\TagsInput;

use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TagsInput;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required(),
            TagsInput::related($product->input('tag_names'), new TagNames),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)]);
    }
}
