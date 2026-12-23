<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Admin\CommentResource;
use App\Admin\Dashboards\DashboardFilters;
use App\Models\Comment;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;
use SortDirection;

/** @extends TableWidget<Comment, DashboardFilters> */
final class PendingComments extends TableWidget
{
    protected string $resource = CommentResource::class;

    public function heading(Context $context): string
    {
        return __('Pending comments');
    }

    public function content(Context $context, WidgetTable $table, Columns $comment): WidgetTable
    {
        return $table->tab('pending')->defaultSort($comment->created_at, SortDirection::Descending)->recordActions();
    }
}
