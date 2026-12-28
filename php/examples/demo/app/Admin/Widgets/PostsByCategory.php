<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Admin\Dashboards\DashboardFilters;
use App\Admin\PostResource;
use App\Models\Post;
use Carbon\CarbonImmutable;
use Halogen\Eloquent\Columns;
use Halogen\I18n\Timezone;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\ListUrl;
use Halogen\Widgets\Partition;

/**
 * The sections, or the subsections of the one that the filters name.
 *
 * @extends ChartWidget<DashboardFilters>
 */
final class PostsByCategory extends ChartWidget
{
    public function heading(Context $context): string
    {
        return $context->filters->category_id === null ? __('Published posts by section') : __('Published posts by subsection');
    }

    public function content(Context $context): Chart
    {
        $filters = $context->filters;
        $post = new Columns(Post::class);
        $posts = $context->scope(Post::query())->where('published', true);
        if ($filters->hasDays()) {
            [$from, $to] = $filters->days();
            $start = fn (CarbonImmutable $day): CarbonImmutable => $day->shiftTimezone(Timezone::current())->startOfDay()->utc();
            $posts->where('published_at', '>=', $start($from))->where('published_at', '<', $start($to->addDay()));
        }
        $sections = $filters->category_id === null
            ? Partition::by($posts, $post->category->name)
            : Partition::by($posts->where('category_id', $filters->category_id), $post->subcategory->name);
        // The posts list has no filter on the publication's days, nor on the subsection.
        if (! $filters->hasDays() && $filters->category_id === null) {
            $sections->urlUsing(fn (string $section): ListUrl => ListUrl::to(PostResource::class)->filter($post->published, true)->filter('category', $section));
        }

        return Chart::doughnut()->partition(__('Posts'), $sections->count());
    }
}
