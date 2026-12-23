<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Article, NoInput> */
final class FeatureSelected extends BulkAction
{
    protected string $model = Article::class;

    public function definition(Definition $action): Definition
    {
        return $action->queued();
    }

    public function ability(): string
    {
        return config()->string('wire.feature', 'update');
    }

    public function handle(Model $record, Input $input): void
    {
        $record->update(['featured' => true]);
    }
}
