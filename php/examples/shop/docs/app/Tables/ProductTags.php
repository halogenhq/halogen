<?php

declare(strict_types=1);

namespace Docs\Tables;

use App\Models\Product;
use App\Models\ProductTag;
use App\Models\Tag;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Product, Tag> */
final class ProductTags extends RelationManager
{
    public function relationship(Columns $product): Relation
    {
        return $product->tags;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([TextInput::make($tag->name)->required()->maxLength(255)]);
    }

    // #region tables/relationship-columns/join-row
    public function table(Columns $tag): Table
    {
        $link = new Columns(ProductTag::class);

        return Table::make([
            TextColumn::make($tag->name),
            TextColumn::make($link->curated)->label('Chosen by the team'),
        ]);
    }
    // #endregion tables/relationship-columns/join-row
}
