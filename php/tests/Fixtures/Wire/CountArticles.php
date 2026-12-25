<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\ResourceAction;
use Halogen\Tests\Fixtures\Newsroom\Article;

/** @extends ResourceAction<Article, NoInput> */
final class CountArticles extends ResourceAction
{
    protected string $model = Article::class;

    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action;
    }

    public function handle(Input $input): ?ActionResult
    {
        return null;
    }
}
