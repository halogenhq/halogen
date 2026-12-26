<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Tests\Fixtures\Newsroom\Article;

/** @extends BulkAction<Article, NoInput> */
final class FeatureSelected extends BulkAction
{
    public function definition(Definition $action): Definition
    {
        return $action->queued();
    }

    public function ability(): string
    {
        return config()->string('wire.feature', 'update');
    }

    public function handle(Article $record): void
    {
        $record->update(['featured' => true]);
    }
}
