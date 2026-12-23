<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Models\Category;
use App\Models\Post;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Interval;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Trend;
use Halogen\Widgets\TrendValue;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Auth;

final class PostsPerWeek extends ChartWidget
{
    public function heading(Context $context): string
    {
        return __('Published per week');
    }

    public function content(Context $context): Chart
    {
        // An unpublished post keeps its publication time.
        $posts = $context->scope(Post::query())->where('published', true);
        if (isset($context->tableQuery()?->filters->entries['mine'])) {
            $posts->where('user_id', Auth::id());
        }
        $weekly = fn (Builder $posts): array => Trend::of($posts, (new Columns(Post::class))->published_at)->per(Interval::Week)->last(8)->count();
        $chart = Chart::bar()->stacked();
        foreach ($context->scope(Category::query())->whereNull('parent_id')->orderBy('name')->get() as $section) {
            $chart->trend($section->name, $weekly($posts->clone()->where('category_id', $section->id)));
        }
        $unfiled = $weekly($posts->clone()->whereNull('category_id'));

        return array_any($unfiled, fn (TrendValue $week): bool => $week->value > 0) ? $chart->trend(__('No section'), $unfiled) : $chart;
    }
}
