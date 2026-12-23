<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\Tag;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Derive;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Tag> */
final class TagResource extends Resource
{
    protected string $model = Tag::class;

    public function isSimple(): bool
    {
        return true;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([
            TextInput::make($tag->name)->required()->maxLength(255)->unique(),
            TextInput::make($tag->slug)->deriveFrom($tag->name, Derive::Slug)->required()->maxLength(255)->unique(),
        ]);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([TextColumn::make($tag->name)->sortable()->searchable()]);
    }
}
