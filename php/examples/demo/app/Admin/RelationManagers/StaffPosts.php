<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

use App\Admin\Actions\Publish;
use App\Admin\Filters\ReadingTime;
use App\Admin\RefusesTakenSlug;
use App\Enums\Stage;
use App\Models\Post;
use App\Models\User;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\IconColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends RelationManager<User, Post> */
final class StaffPosts extends RelationManager
{
    use RefusesTakenSlug;

    public function relationship(Columns $member): Relation
    {
        return $member->posts;
    }

    public function title(): string
    {
        return __('Posts');
    }

    public function icon(): Icon
    {
        return Icon::Newspaper;
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    public function badge(Model $member): ?NavigationBadge
    {
        $posts = $member->posts()->count();

        return $posts === 0 ? null : new NavigationBadge((string) $posts);
    }

    /** A moderator or a viewer writes nothing. */
    public function isVisible(Model $member): bool
    {
        return $member->role->canEdit() || $member->role->isWriter();
    }

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title)->required()->maxLength(255),
            Select::enum($post->stage)->default(Stage::Pitch),
            Select::relationship($post->category->name)->label(__('Category')),
            // An editor who files a writer's pitch tags it with a topic the magazine hasn't covered yet.
            Select::belongsToMany($post->tags->name)->label(__('Tags'))->createOptionForm(),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->title)->sortable()->searchable(),
            TextColumn::enum($post->stage)->badge()->withoutIcons(),
            IconColumn::boolean($post->published),
            TextColumn::make($post->published_at)->date()->sortable(),
            TextColumn::make($post->fee)->money('VND')->default(0)->visibleFor('viewFee'),
        ])
            ->filters([
                SelectFilter::relationship($post->category->name)->label(__('Category')),
                ReadingTime::filter(),
            ])
            ->simplePaginate()->recordActions([EditAction::make(), Publish::class, DeleteAction::make()])->toolbarActions([]);
    }

    /** The fee is among its columns for those who see it. */
    public function export(Columns $post): Exporter
    {
        return Exporter::make();
    }
}
