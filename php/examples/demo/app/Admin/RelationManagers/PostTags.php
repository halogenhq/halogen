<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

use App\Models\Post;
use App\Models\Tag;
use Halogen\Action\AttachAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DetachBulkAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/** @extends RelationManager<Post, Tag> */
final class PostTags extends RelationManager
{
    public function relationship(Columns $post): Relation
    {
        return $post->tags;
    }

    public function title(): string
    {
        return __('Tags');
    }

    public function icon(): Icon
    {
        return Icon::Tags;
    }

    public function recordTitle(Columns $tag): Column
    {
        return $tag->name;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([
            TextInput::make($tag->name)->required()->maxLength(255),
            TextInput::make($tag->handle)->stripCharacters(' ', '-')->required()->alphaNum(),
        ]);
    }

    // The post takes the title's own tag of the handle or the name rather than a second one.
    public function createRecord(Model $tag, array $inputs): Model
    {
        $tag->handle = Str::lower($tag->handle);
        $own = fn (string $column, string $value): ?Tag => Tag::query()->where('publication_id', $tag->publication_id)->where($column, $value)->first();

        return $own('handle', $tag->handle) ?? $own('name', $tag->name) ?? parent::createRecord($tag, $inputs);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([
            TextColumn::make($tag->name)->sortable()->searchable(),
            TextColumn::make($tag->handle)->prefix('#'),
        ])->recordActions([EditAction::make(), DetachAction::make()])->toolbarActions([DetachBulkAction::make()]);
    }

    public function headerActions(Columns $tag): array
    {
        // Editors know a tag by its handle as often as by its name.
        return [CreateAction::make(), AttachAction::make()->preload()->searchColumns($tag->handle, $tag->name)];
    }
}
