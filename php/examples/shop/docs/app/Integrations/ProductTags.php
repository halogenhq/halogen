<?php

declare(strict_types=1);

namespace Docs\Integrations;

use App\Models\Product;
use App\Models\Tag;
use Halogen\Action\AttachAction;
use Halogen\Action\DetachAction;
use Halogen\Eloquent\Column;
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

    public function recordTitle(Columns $tag): Column
    {
        return $tag->name;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([TextInput::make($tag->name)->required()]);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([TextColumn::make($tag->name)])->recordActions([DetachAction::make()]);
    }

    public function headerActions(Columns $tag): array
    {
        return [AttachAction::make()];
    }
}
