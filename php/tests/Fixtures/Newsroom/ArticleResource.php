<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\Page;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Article> */
class ArticleResource extends Resource
{
    protected string $model = Article::class;

    public function tenantOwnershipRelationship(Columns $article): Relation
    {
        return $article->issue;
    }

    public function recordTitle(Columns $article): Column
    {
        return $article->title;
    }

    public function form(Columns $article): Form
    {
        return Form::make([
            TextInput::make($article->title)->required()->unique()->maxLength(120),
            Select::relationship($article->issue->title)->required(),
            Select::relationship($article->author->name)->required(),
        ]);
    }

    public function table(Columns $article): Table
    {
        return Table::make([
            TextColumn::make($article->title)->searchable()->sortable(),
            TextColumn::relationship($article->author->name)->searchable()->sortable(),
        ])->filters([
            TernaryFilter::make($article->featured),
            TernaryFilter::nullable($article->printed_at)->name('printed'),
            SelectFilter::make($article->section)->options(['news' => 'News', 'culture' => 'Culture']),
            SelectFilter::enum($article->status)->multiple(),
            SelectFilter::relationship($article->issue->title),
            SelectFilter::relationship($article->author->name),
        ])->recordActions([
            EditAction::make(),
            DeleteAction::make(),
            ReplicateAction::make()->mutateRecordDataUsing(fn (array $values, Article $article): array => [...$values, 'title' => "Copy of {$article->title}"]),
            Move::class,
        ])->toolbarActions([DeleteBulkAction::make(), MoveSelected::class]);
    }

    public function headerWidgets(): array
    {
        return [ArticleFigures::make()->on(Page::Index)->eager()->cache(60, 60)];
    }
}
