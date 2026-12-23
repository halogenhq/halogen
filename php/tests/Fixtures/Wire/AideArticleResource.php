<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Action\DeleteBulkAction;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;

/** The articles as the assistant reaches them. */
final class AideArticleResource extends ArticleResource
{
    public function table(Columns $article): Table
    {
        return Table::make([
            TextColumn::make($article->title)->searchable()->sortable(),
            TextColumn::relationship($article->author->name)->searchable()->sortable(),
            TextColumn::relationship($article->issue->title),
            TextColumn::make($article->status),
            TextColumn::make($article->featured),
            TextColumn::make($article->position),
            TextColumn::make($article->printed_at)->dateTime(),
            TextColumn::make($article->created_at)->dateTime()->visibleFor('annotate'),
        ])->filters([SelectFilter::make($article->section)->options(['news' => 'News', 'culture' => 'Culture'])])
            ->toolbarActions([DeleteBulkAction::make(), FileSelected::class]);
    }

    public function ai(Columns $article): AiAccess
    {
        return AiAccess::read()->create()->update()->delete()->bulkAction(FileSelected::class)->description('What an issue prints.');
    }
}
