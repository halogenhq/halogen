<?php

declare(strict_types=1);

namespace Docs\Hooks;

// #region resources/lifecycle-hooks/manager
use App\Models\Product;
use App\Models\Tag;
use Halogen\Action\AttachAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DetachAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Support\Str;

/** @extends RelationManager<Product, Tag> */
class ProductTags extends RelationManager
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
        return Table::make([TextColumn::make($tag->name)])
            ->recordActions([
                EditAction::make()->saveUsing(fn (Tag $tag) => $tag->saveOrFail()),
                DetachAction::make(),
            ])
            ->toolbarActions([]);
    }

    public function headerActions(Columns $tag): array
    {
        return [
            CreateAction::make()->createUsing(function (Tag $tag): Tag {
                $tag->slug = Str::slug($tag->name);
                $tag->saveOrFail();

                return $tag;
            }),
            AttachAction::make(),
        ];
    }
}
// #endregion resources/lifecycle-hooks/manager
