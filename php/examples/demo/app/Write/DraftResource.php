<?php

declare(strict_types=1);

namespace App\Write;

use App\Admin\Actions\SubmitForReview;
use App\Admin\RefusesTakenSlug;
use App\Enums\Stage;
use App\Models\Post;
use App\Models\User;
use Halogen\Action\Definition;
use Halogen\Action\DeleteAction;
use Halogen\Ai\AiAccess;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\RichEditor;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use SortDirection;

/**
 * A writer's own pitches and drafts. A published post belongs to the editors, in /admin.
 *
 * @extends \Halogen\Resource<Post>
 */
#[Navigation(icon: Icon::PenLine, sort: 1)]
#[Slug('drafts')]
final class DraftResource extends Resource
{
    use RefusesTakenSlug;

    protected string $model = Post::class;

    public function navigationLabel(): string
    {
        return __('My posts');
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    public function version(Columns $post): Column
    {
        return $post->lock_version;
    }

    public function tenantOwnershipRelationship(Columns $post): Relation
    {
        return $post->publication;
    }

    public function query(Builder $query): Builder
    {
        return $query->where('user_id', Auth::id())->where('published', false);
    }

    public function ai(Columns $post): AiAccess
    {
        return AiAccess::read();
    }

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title)->required()->maxLength(255)->autofocus(),
            // The editors take a post on from there.
            ToggleButtons::make($post->stage)
                ->options([Stage::Pitch->value => __('Pitch'), Stage::Draft->value => __('Draft')])
                ->colors([Stage::Pitch->value => Stage::Pitch->color(), Stage::Draft->value => Stage::Draft->color()])
                ->icons([Stage::Pitch->value => Stage::Pitch->icon(), Stage::Draft->value => Stage::Draft->icon()])
                ->default(Stage::Pitch)
                ->grouped()
                ->hiddenOn(Operation::Edit),
            Textarea::make($post->excerpt)->rows(3)->autosize()->nullable()->maxLength(500),
            // The article's images stay on the private disk beside those that the editors attach in `/admin`.
            RichEditor::make($post->content)->nullable()->fileAttachmentsDisk('local')->fileAttachmentsDirectory('posts'),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->title)->description($post->excerpt)->searchable()->sortable(),
            TextColumn::make($post->stage)->badge()->labels(Stage::options())->colors(Stage::colors()),
            TextColumn::make($post->updated_at)->label(__('Updated'))->since()->sortable(),
        ])->defaultSort($post->updated_at, SortDirection::Descending);
    }

    public function editHeaderActions(Columns $post): array
    {
        return [DeleteAction::make(), SubmitForReview::using(fn (Definition $action): Definition => $action->label(__('Send to the editors'))->color(Color::Primary))];
    }

    public function mutateBeforeCreate(array $attributes): array
    {
        return [...$attributes, 'user_id' => Auth::id()];
    }

    public function beforeCreate(Model $post): void
    {
        $user = Auth::user();
        if ($user instanceof User) {
            $user->refuseAnotherDraft();
        }
    }
}
