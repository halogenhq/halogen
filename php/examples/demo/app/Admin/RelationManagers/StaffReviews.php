<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

use App\Models\Post;
use App\Models\User;
use Halogen\Action\AssociateAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** @extends RelationManager<User, Post> */
final class StaffReviews extends RelationManager
{
    public function relationship(Columns $member): Relation
    {
        return $member->reviewedPosts;
    }

    public function title(): string
    {
        return __('Reviews');
    }

    public function icon(): Icon
    {
        return Icon::ClipboardCheck;
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    /** The drafts that still await their review. */
    public function badge(Model $member): ?NavigationBadge
    {
        $awaiting = $member->reviewedPosts()->where('published', false)->count();

        return $awaiting === 0 ? null : new NavigationBadge((string) $awaiting, Color::Warning, __('Awaiting review'));
    }

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title)->required()->maxLength(255),
            Textarea::make($post->excerpt)->rows(3),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->title)->searchable(),
            // A reviewer takes a writer's drafts together.
            TextColumn::relationship($post->user->name)->label(__('Author'))->urlToRelated()->sortable(),
        ])->cursorPaginate()->recordActions([ViewAction::make(), DissociateAction::make()])->toolbarActions([]);
    }

    public function headerActions(Columns $post): array
    {
        return [AssociateAction::make()->pickFromTable()->queryUsing(fn (Builder $posts): Builder => $posts->where('published', false))];
    }
}
