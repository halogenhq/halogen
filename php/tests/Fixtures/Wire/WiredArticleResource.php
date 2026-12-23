<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\Move;
use Halogen\Tests\Fixtures\Newsroom\MoveSelected;

final class WiredArticleResource extends ArticleResource
{
    public function api(Columns $article): ApiAccess
    {
        return ApiAccess::read()->create()->update()->delete()->action(Move::class)->bulkAction(MoveSelected::class);
    }
}
