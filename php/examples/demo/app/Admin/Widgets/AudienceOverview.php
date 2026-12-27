<?php

declare(strict_types=1);

namespace App\Admin\Widgets;

use App\Admin\CommentResource;
use App\Admin\Dashboards\DashboardFilters;
use App\Enums\CommentStatus;
use App\Enums\SubscriberStatus;
use App\Models\Comment;
use App\Models\Meetup;
use App\Models\Subscriber;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\ListUrl;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatRange;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Halogen\Widgets\Trend;
use Halogen\Widgets\TrendValue;
use Illuminate\Support\Facades\Gate;

/** @extends StatsOverviewWidget<DashboardFilters> */
final class AudienceOverview extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $pending = $context->scope(Comment::query())->where('status', CommentStatus::Pending);

        return StatsOverview::make([
            ...(Gate::allows('viewAny', Subscriber::class) ? [$this->newSubscribers($context)] : []),
            Stat::count(__('Pending comments'), $pending)->icon(Icon::MessageSquare)->url(ListUrl::to(CommentResource::class)->tab('pending')),
            Stat::count(__('Upcoming meetups'), Meetup::query()->where('starts_at', '>=', now()))->icon(Icon::CalendarDays),
        ]);
    }

    /**
     * @param  Context<DashboardFilters>  $context
     * @return Stat<Subscriber>
     */
    private function newSubscribers(Context $context): Stat
    {
        $subscribed = $context->scope(Subscriber::query())->where('status', SubscriberStatus::Subscribed);
        $joined = (new Columns(Subscriber::class))->created_at;
        $days = Trend::of($subscribed->clone(), $joined)->last(30)->count();

        return Stat::count(__('New subscribers'), $subscribed)
            ->comparePrevious($joined, 30)
            ->ranges(StatRange::days(7), StatRange::days(30), StatRange::days(90), StatRange::monthToDate(), StatRange::quarterToDate())
            ->icon(Icon::Users)
            ->color(Color::Success)
            ->chart(array_map(fn (TrendValue $day): int|float => $day->value, $days));
    }
}
