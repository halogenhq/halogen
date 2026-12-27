<?php

declare(strict_types=1);

namespace App\Admin\Dashboards;

use App\Admin\Widgets\AudienceOverview;
use App\Admin\Widgets\NewSubscribers;
use App\Admin\Widgets\NextMeetup;
use App\Admin\Widgets\PendingComments;
use App\Admin\Widgets\PostsByCategory;
use App\Admin\Widgets\PostsPerWeek;
use App\Admin\Widgets\WriterFees;
use App\Models\Comment;
use App\Models\Post;
use App\Models\Subscriber;
use Halogen\Attributes\Slug;
use Halogen\Dashboard;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateRangePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Health\HealthSummary;

/**
 * The editor-in-chief's morning.
 *
 * @extends Dashboard<DashboardFilters>
 */
#[Slug('')]
final class AdminDashboard extends Dashboard
{
    protected string $filters = DashboardFilters::class;

    public function ability(): string
    {
        return 'view-panel';
    }

    /** They look at the same days and section each morning, from wherever they open the panel. */
    public function shouldPersistFilters(): bool
    {
        return true;
    }

    public function filtersForm(Columns $filters): Form
    {
        return Form::make([
            DateRangePicker::make($filters->from, $filters->to)->label(__('Days'))->startLabel(__('From'))->endLabel(__('To'))->withoutTime(),
            Select::relationship((new Columns(Post::class))->category->name)->label(__('Section'))->placeholder(__('Every section'))->nullable()->visibleFor('view-sections'),
        ])->columns(2);
    }

    public function widgets(): array
    {
        return [
            // The morning's figures show with the page.
            AudienceOverview::make()->eager()->columnSpanFull()->live(Comment::class),
            WriterFees::make()->visibleFor('viewFee', Post::class),
            // Counting the subscribers by day is expensive, and changes slowly.
            NewSubscribers::make()->visibleFor('viewAny', Subscriber::class)->cache(600, 3600),
            PostsByCategory::class,
            PendingComments::make()->poll(30)->placeholderHeight(320),
            NextMeetup::class,
            // The posts list shows it already, so whoever wants it in the morning too adds it.
            PostsPerWeek::make()->hiddenByDefault(),
        ];
    }

    /** The morning's figures are the magazine's, and Health counts its problems in the sidebar. */
    public function withoutPanelWidgets(): array
    {
        return [HealthSummary::class];
    }
}
