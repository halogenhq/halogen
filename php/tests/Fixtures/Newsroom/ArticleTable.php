<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;

/** @extends TableWidget<Article> */
final class ArticleTable extends TableWidget
{
    protected string $resource = ArticleResource::class;

    public function content(Context $context, WidgetTable $table, Columns $columns): WidgetTable
    {
        return $table;
    }
}
