<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Action\DeleteBulkAction;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;

/** The articles as the assistant reaches them. */
final class AideArticleResource extends ArticleResource
{
    public function table(Columns $article): Table
    {
        return parent::table($article)->toolbarActions([DeleteBulkAction::make(), FileSelected::class]);
    }

    public function ai(Columns $article): AiAccess
    {
        return AiAccess::read()->create()->update()->delete()->bulkAction(FileSelected::class)->description('What an issue prints.');
    }
}
