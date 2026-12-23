<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Action\DeleteBulkAction;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\Move;
use Halogen\Tests\Fixtures\Newsroom\MoveSelected;

final class WiredArticleResource extends ArticleResource
{
    public function table(Columns $article): Table
    {
        return parent::table($article)->toolbarActions([DeleteBulkAction::make(), MoveSelected::class, FeatureSelected::class]);
    }

    public function globalSearch(Columns $article): GlobalSearch
    {
        return GlobalSearch::make([$article->title])->detailsUsing(fn (Article $article): array => ['Section' => (string) $article->section]);
    }

    public function api(Columns $article): ApiAccess
    {
        return ApiAccess::read()->create()->update()->delete()->action(Move::class)->bulkAction(MoveSelected::class);
    }

    public function ai(Columns $article): AiAccess
    {
        return AiAccess::read()->create()->update()->delete()->action(Move::class)->bulkAction(MoveSelected::class)->bulkAction(FeatureSelected::class)->bulkAction(DeleteBulkAction::class)->description('What an issue prints.');
    }
}
