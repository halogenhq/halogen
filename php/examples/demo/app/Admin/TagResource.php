<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\Tag;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Derive;
use Halogen\Schema\Width;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Tag> */
final class TagResource extends Resource
{
    public function recordTitle(Columns $tag): Column
    {
        return $tag->name;
    }

    public function isSimple(): bool
    {
        return true;
    }

    public function tenantOwnershipRelationship(Columns $tag): Relation
    {
        return $tag->publication;
    }

    /** Editors reach the tags from the header of the posts' list. */
    public function hasNavigation(): bool
    {
        return false;
    }

    public function ai(Columns $tag): AiAccess
    {
        return AiAccess::read();
    }

    public function form(Columns $tag): Form
    {
        return Form::make([
            TextInput::make($tag->name)->required()->maxLength(255)->unique(),
            TextInput::make($tag->handle)->deriveFrom($tag->name, Derive::Lowercase)->prefix('#')->stripCharacters(' ', '-')->required()->maxLength(255)->alphaNum()->unique(),
        ])->maxWidth(Width::Lg);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([
            TextColumn::make($tag->name)->sortable()->searchable(),
            TextColumn::make($tag->handle)->prefix('#')->copyable(),
            TextColumn::count($tag->posts)->label(__('Posts'))->sortable(),
        ]);
    }
}
