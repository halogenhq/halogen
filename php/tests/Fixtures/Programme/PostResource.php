<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Programme;

use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Table\Lens;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\ToggleColumn;
use Halogen\Tests\Fixtures\Academy\Announce;
use Halogen\Tests\Fixtures\Academy\Pin;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Widgets\Placement;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Auth;

/** @extends \Halogen\Resource<Post> */
final class PostResource extends Resource
{
    protected string $model = Post::class;

    public function query(Builder $query): Builder
    {
        return Auth::guest() ? $query->where('status', '!=', 'draft') : $query;
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title)->required(),
            Toggle::make($post->featured),
            Select::relationship($post->author->name),
            TextInput::make($post->fee)->visibleFor('seeFee'),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->title)->action(Pin::class)->searchable()->sortable(),
            ToggleColumn::make($post->featured),
            TextColumn::make($post->fee)->visibleFor('seeFee'),
        ])
            ->expand(Infolist::make([TextEntry::make($post->title), TextEntry::make($post->fee)->visibleFor('seeFee')]))
            ->filters([
                SelectFilter::make($post->status)->optionsUsing(fn (User $user): array => ['published' => $user->name]),
                SelectFilter::relationship($post->author->name),
            ])
            ->recordActions([EditAction::make(), Pin::class])
            ->toolbarActions([DeleteBulkAction::make()]);
    }

    public function indexHeaderActions(): array
    {
        return [Announce::class];
    }

    public function relationManagers(): array
    {
        return [PostComments::class];
    }

    public function lenses(Columns $post): array
    {
        return [Lens::make('open')->table(fn (): Table => Table::make([TextColumn::make($post->title)]))];
    }

    public function headerWidgets(): array
    {
        return [new Placement(PostFigures::class)];
    }

    public function hasDiscussions(): bool
    {
        return true;
    }

    public function export(Columns $post): Exporter
    {
        return Exporter::make([ExportColumn::make($post->title)]);
    }

    public function api(Columns $post): ApiAccess
    {
        return ApiAccess::read();
    }

    public function ai(Columns $post): AiAccess
    {
        return AiAccess::read();
    }
}
