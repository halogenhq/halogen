<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\ActionGroup;
use Halogen\Action\Definition;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\Page;
use Halogen\Action\ReplicateAction;
use Halogen\Action\UrlAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\ContainerSize;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<Post> */
final class StoryResource extends Resource
{
    protected string $model = Post::class;

    public function slug(): string
    {
        return 'stories';
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    public function query(Builder $query): Builder
    {
        return $query->where('title', '!=', 'Secret');
    }

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title)->required()->maxLength(20),
            Select::relationship($post->author->name)->required(),
            Toggle::make($post->featured),
            TextInput::make($post->fee)->visibleFor('viewFee'),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([TextColumn::make($post->title)->searchable()])
            ->recordActions([
                Publish::class,
                Assign::class,
                Retitle::class,
                Export::class,
                Visit::class,
                CopyAuthor::class,
                UrlAction::make('Read')->urlUsing(fn (Post $post): string => $post->featured ? 'javascript:alert(1)' : "/blog/{$post->id}")->openUrlInNewTab(),
                ActionGroup::make([
                    ViewAction::make()->inModal(),
                    EditAction::make(),
                    DeleteAction::make()->visibleUsing(fn (Post $post): bool => ! $post->featured),
                    ReplicateAction::make()->excludedAttributes([$post->featured])
                        ->mutateRecordDataUsing(fn (array $values, Post $post): array => [...$values, 'title' => "Copy of {$post->title}"]),
                ]),
            ])
            ->toolbarActions([PublishSelected::class, PublishTogether::class, Digest::class, Clippings::class, DeleteBulkAction::make()])
            ->emptyStateActions(SyncFeed::class);
    }

    public function headerWidgets(): array
    {
        return [
            StoryFigures::make()->on(Page::Index)->cache(60, 600),
            StoryTrend::make()->on(Page::Index)->poll(30)->columnSpan(['default' => 1, 'xl' => 2])->visibleFrom(ContainerSize::Md)->placeholderHeight(320)->visibleFor('feature'),
            Byline::make()->on(Page::View, Page::Edit)->eager()->visibleFor('viewFee'),
        ];
    }

    public function footerWidgets(): array
    {
        return [LatestStories::make()->on(Page::View)];
    }

    public function indexHeaderActions(): array
    {
        return [SyncFeed::class, UrlAction::make('Guidelines')->url('https://example.com/guide')->visibleFor('create')];
    }

    public function createHeaderActions(): array
    {
        return [PrintIndex::class];
    }

    public function editHeaderActions(Columns $post): array
    {
        return [
            ...parent::editHeaderActions($post),
            Sign::class,
            Export::using(fn (Definition $action): Definition => $action->name('signed-export')->schema(VisitInput::class, fn (Columns $input): array => [
                TextInput::make($input->url)->required(),
                TextInput::make($input->input('current_password'))->password()->currentPassword()->required(),
            ])),
        ];
    }

    public function viewHeaderActions(Columns $post): array
    {
        return [Publish::class, ActionGroup::make([UrlAction::make('Preview')->url('https://example.com/preview')])];
    }
}
